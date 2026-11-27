//! Per-connection message dispatch.
//!
//! One TCP connection carries heartbeats, discovery, task results and admin
//! commands. The connection handler owns the read half and shares a single
//! write half through the registry, so replies and coordinator-initiated task
//! assignments can never interleave frames on the same socket.

use std::net::TcpStream;
use std::sync::Arc;
use std::sync::Mutex;

use dcn_base::bytes::BytePayload;
use dcn_base::constants::COORDINATOR_SENDER_NAME;
use dcn_base::ids::NodeId;
use dcn_base::ids::NodeIdList;
use dcn_base::ids::SenderId;
use dcn_base::message_type::MessageType;
use dcn_model::task::TargetSelection;
use dcn_protocol::messages::MessageEnvelope;
use dcn_protocol::serialization::MessageCodec;
use dcn_transport::tcp::TcpStreamIO;

use crate::coordinator::Coordinator;

pub fn handle_connection(coordinator: Coordinator, mut stream: TcpStream) {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator);
    let peer = stream.peer_addr().map(|a| a.to_string()).unwrap_or_default();
    logger.info(format_args!("connection from {}", peer));

    // The write half is shared with the registry so every write to this socket
    // is serialized by one mutex.
    let writer = match stream.try_clone() {
        Ok(clone) => Arc::new(Mutex::new(clone)),
        Err(error) => {
            logger.warn(format_args!("could not duplicate connection: {}", error));
            return;
        }
    };

    let mut tracked: Option<NodeId> = None;
    loop {
        // Read one frame.
        let frame = match TcpStreamIO::read_frame(&mut stream) {
            Ok(frame) => frame,
            Err(_) => break,
        };
        let envelope = match MessageCodec::decode_envelope(&frame) {
            Ok(envelope) => envelope,
            Err(error) => {
                logger.warn(format_args!("bad envelope: {}", error.message()));
                break;
            }
        };

        let identified = match envelope.message_type {
            MessageType::Heartbeat => handle_heartbeat(&coordinator, &envelope, &writer),
            MessageType::NodeDiscovery => handle_discovery(&coordinator, &envelope, &writer),
            MessageType::TaskResult => {
                handle_task_result(&coordinator, &envelope);
                None
            }
            MessageType::AdminCommand => {
                handle_admin(&coordinator, &envelope, &writer);
                None
            }
            _ => {
                logger.warn(format_args!("unhandled message type {:?}", envelope.message_type));
                None
            }
        };

        if let Some(node_id) = identified {
            if tracked.as_ref() != Some(&node_id) {
                coordinator.registry.register_shared(&node_id, Arc::clone(&writer));
                logger.info(format_args!("node {} registered for task delivery", node_id));
                tracked = Some(node_id);
            }
        }
    }

    if let Some(node_id) = tracked {
        coordinator.registry.unregister(&node_id);
        logger.info(format_args!("node {} disconnected", node_id));
    }
    if let Err(error) = stream.shutdown(std::net::Shutdown::Both) {
        logger.debug(format_args!("socket shutdown after disconnect failed: {}", error));
    }
}

fn write_envelope(
    coordinator: &Coordinator,
    writer: &Arc<Mutex<TcpStream>>,
    message_type: MessageType,
    payload: BytePayload,
) {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator);
    let reply = MessageEnvelope::new(
        message_type,
        SenderId::from_text(COORDINATOR_SENDER_NAME),
        coordinator.now(),
        payload,
    );
    let encoded = MessageCodec::encode_envelope(&reply);
    let mut guard = match writer.lock() {
        Ok(guard) => guard,
        Err(_) => {
            logger.warn(format_args!("connection is poisoned; dropping reply"));
            return;
        }
    };
    if let Err(error) = TcpStreamIO::write_frame(&mut guard, &encoded) {
        logger.warn(format_args!("reply send failed: {}", error.message()));
    }
}

fn handle_heartbeat(
    coordinator: &Coordinator,
    envelope: &MessageEnvelope,
    writer: &Arc<Mutex<TcpStream>>,
) -> Option<NodeId> {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator);
    let report = match MessageCodec::decode_heartbeat(&envelope.payload) {
        Ok(report) => report,
        Err(error) => {
            logger.warn(format_args!("bad heartbeat: {}", error.message()));
            return None;
        }
    };
    let node_id = report.node_id.clone();
    let node = dcn_model::node::ComputeNode::from_heartbeat(
        node_id.clone(),
        report.resources.clone(),
        report.metrics.clone(),
        coordinator.now(),
    );
    let recording = coordinator.state.record_heartbeat(node_id.clone(), node);
    if recording.is_new() {
        logger.info(format_args!("new node registered: {}", node_id));
    } else {
        logger.debug(format_args!("heartbeat from {}", node_id));
    }
    // Send ack.
    let ack = dcn_protocol::messages::HeartbeatAcknowledgement::new(node_id.clone());
    let payload = MessageCodec::encode_heartbeat_acknowledgement(&ack);
    write_envelope(coordinator, writer, MessageType::HeartbeatResponse, payload);
    Some(node_id)
}

fn handle_discovery(
    coordinator: &Coordinator,
    envelope: &MessageEnvelope,
    writer: &Arc<Mutex<TcpStream>>,
) -> Option<NodeId> {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator);
    let announcement = match MessageCodec::decode_node_discovery(&envelope.payload) {
        Ok(announcement) => announcement,
        Err(error) => {
            logger.warn(format_args!("bad discovery: {}", error.message()));
            return None;
        }
    };
    let node_id = announcement.node_id.clone();
    logger.info(format_args!("discovery from {}", node_id));

    let snapshot = coordinator.state.node_snapshot();
    let tasks = coordinator.state.task_snapshot();
    let report = dcn_protocol::messages::DiscoveryStateReport::new(
        dcn_base::measures::NodeCount::new(snapshot.len() as u32),
        dcn_base::measures::NodeCount::new(snapshot.alive_count() as u32),
        dcn_base::measures::TaskCount::new(tasks.len() as u32),
        coordinator.now(),
    );
    let payload = MessageCodec::encode_discovery_state(&report);
    write_envelope(coordinator, writer, MessageType::NodeDiscoveryResponse, payload);
    Some(node_id)
}

fn handle_task_result(coordinator: &Coordinator, envelope: &MessageEnvelope) {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator);
    let report = match MessageCodec::decode_task_result(&envelope.payload) {
        Ok(report) => report,
        Err(error) => {
            logger.warn(format_args!("bad task result: {}", error.message()));
            return;
        }
    };
    let task_id = report.task_id.clone();
    let outcome = if report.is_success() {
        dcn_model::task::TaskOutcome::Succeeded {
            result: report.result.clone(),
            execution_time: report.execution_time,
        }
    } else if report.status == dcn_base::task_status::TaskStatus::Failed {
        dcn_model::task::TaskOutcome::Failed {
            message: report.result.clone(),
            execution_time: report.execution_time,
        }
    } else if report.status == dcn_base::task_status::TaskStatus::TimedOut {
        dcn_model::task::TaskOutcome::TimedOut
    } else if report.status == dcn_base::task_status::TaskStatus::Cancelled {
        dcn_model::task::TaskOutcome::Cancelled
    } else {
        dcn_model::task::TaskOutcome::Pending
    };
    if !coordinator.state.settle_task(&task_id, outcome, coordinator.now()) {
        logger.warn(format_args!("result for unknown task {}", task_id));
        return;
    }

    // Persist the updated task.
    if let Some(task) = coordinator.state.get_task(&task_id) {
        if let Err(error) = coordinator.store.persist_task(&task) {
            logger.warn(format_args!("could not persist task {}: {}", task_id, error.message()));
        }
    }
    logger.info(format_args!("task {} completed with status {}", task_id, report.status.as_label()));
}

fn handle_admin(
    coordinator: &Coordinator,
    envelope: &MessageEnvelope,
    writer: &Arc<Mutex<TcpStream>>,
) {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator);
    let request = match MessageCodec::decode_admin_request(&envelope.payload) {
        Ok(request) => request,
        Err(error) => {
            logger.warn(format_args!("bad admin request: {}", error.message()));
            return;
        }
    };
    let command_text = request.as_str().into_owned();
    let response_text = dispatch_admin_command(coordinator, command_text.as_str());
    let reply = dcn_protocol::messages::AdminCommandReply::from_text(response_text.as_str());
    let payload = MessageCodec::encode_admin_reply(&reply);
    write_envelope(coordinator, writer, MessageType::AdminResponse, payload);
}

fn dispatch_admin_command(coordinator: &Coordinator, command_text: &str) -> String {
    let invocation = match dcn_base::admin_command::AdminCommandParser::parse(command_text) {
        Ok(Some(invocation)) => invocation,
        Ok(None) => return String::from("Unknown command"),
        Err(error) => return error.message(),
    };
    let args: Vec<String> = invocation
        .arguments
        .items
        .iter()
        .map(|item| item.as_text().into_owned())
        .collect();

    match invocation.command {
        dcn_base::admin_command::AdminCommand::Help => String::from(
            "DCN Admin - help, list-nodes, status, metrics, tasks, set-limit, set-targets, node-metrics, cancel-task, set-priority, exit",
        ),
        dcn_base::admin_command::AdminCommand::ListNodes => {
            let snapshot = coordinator.state.node_snapshot();
            build_nodes_json(&snapshot)
        }
        dcn_base::admin_command::AdminCommand::GetNetworkStatus => {
            let alive = coordinator.state.alive_node_count();
            let total = coordinator.state.node_count();
            let tasks = coordinator.state.task_count();
            format!("Nodes: {}/{} alive, Tasks: {}", alive, total, tasks)
        }
        dcn_base::admin_command::AdminCommand::GetNetworkMetrics => {
            let snapshot = coordinator.state.node_snapshot();
            let tasks = coordinator.state.task_snapshot();
            dcn_metrics::MetricsAggregator::format_admin_metrics(&snapshot, &tasks)
        }
        dcn_base::admin_command::AdminCommand::ViewTaskQueue => {
            let tasks = coordinator.state.task_snapshot();
            format!("Total tasks: {}", tasks.len())
        }
        dcn_base::admin_command::AdminCommand::GetNodeMetrics => {
            if let Some(node_id_text) = args.first() {
                let node_id = NodeId::from_text(node_id_text.as_str());
                let snapshot = coordinator.state.node_snapshot();
                match dcn_metrics::MetricsAggregator::node_reading(&node_id, &snapshot) {
                    Some(reading) => {
                        dcn_metrics::MetricsAggregator::format_node_metrics(&reading.node_id, &reading.metrics)
                    }
                    None => format!("unknown node {}", node_id_text),
                }
            } else {
                String::from("node-metrics requires a node id")
            }
        }
        dcn_base::admin_command::AdminCommand::SetNodeLimit => {
            match invocation.as_set_node_limit() {
                Ok(resolved) => {
                    let node_id = resolved.node_id.clone();
                    let current = coordinator.state.get_node(&node_id);
                    match current {
                        Some(node) => {
                            let new_resources = node.resources.with_contribution(
                                dcn_base::measures::ContributionBasisPoints::from_fraction_f64(
                                    resolved.percent.as_percent_f64() / 100.0,
                                ),
                            );
                            coordinator.state.set_node_resources(&node_id, new_resources);
                            format!(
                                "set-limit: {} contribution set to {}%",
                                node_id,
                                resolved.percent.as_percent_f64()
                            )
                        }
                        None => format!("unknown node {}", node_id),
                    }
                }
                Err(error) => error.message(),
            }
        }
        dcn_base::admin_command::AdminCommand::SetComputeTargets => {
            let selection = if args.is_empty() {
                TargetSelection::AnyNode
            } else {
                let mut list = NodeIdList::empty();
                for arg in args.iter() {
                    list.push(NodeId::from_text(arg.as_str()));
                }
                TargetSelection::OnlyNodes(list)
            };
            let applied = coordinator.set_compute_targets(selection);
            format!(
                "set-targets: {} queued task(s) updated",
                applied
            )
        }
        dcn_base::admin_command::AdminCommand::CancelTask => {
            if let Some(task_id_text) = args.first() {
                let task_id = dcn_base::ids::TaskId::from_text(task_id_text.as_str());
                if coordinator.state.remove_task(&task_id) {
                    if let Err(error) = coordinator.store.delete_task(task_id_text.as_str()) {
                        return format!(
                            "task {} cancelled (persistence error: {})",
                            task_id_text,
                            error.message()
                        );
                    }
                    format!("task {} cancelled", task_id_text)
                } else {
                    format!("unknown task {}", task_id_text)
                }
            } else {
                String::from("cancel-task requires a task id")
            }
        }
        dcn_base::admin_command::AdminCommand::SetNodePriority => {
            if args.len() >= 2 {
                let node_id = NodeId::from_text(args[0].as_str());
                let priority: u8 = args[1].parse().unwrap_or(5);
                if let Some(node) = coordinator.state.get_node(&node_id) {
                    let new_resources = node
                        .resources
                        .with_priority(dcn_base::measures::PriorityLevel::new(priority));
                    coordinator.state.set_node_resources(&node_id, new_resources);
                    format!("set-priority: {} set to {}", args[0], priority)
                } else {
                    format!("unknown node {}", args[0])
                }
            } else {
                String::from("set-priority requires node_id and priority")
            }
        }
        dcn_base::admin_command::AdminCommand::Exit => String::from("exit"),
    }
}

fn build_nodes_json(snapshot: &dcn_model::node::NodeSnapshot) -> String {
    let mut text = String::from("{\"nodes\":[");
    let mut first = true;
    for node in snapshot.nodes.iter() {
        if !first {
            text.push(',');
        }
        first = false;
        text.push_str(&format!(
            "{{\"id\":\"{}\",\"cpu_cores\":{},\"gpu_devices\":{},\"ram_gb\":{},\"alive\":{},\"cpu_util\":{},\"ram_usage_mb\":{}}}",
            node.node_id.as_text(),
            node.resources.total_cpu_cores.as_u32(),
            node.resources.total_gpu_devices.as_u32(),
            node.resources.total_ram.as_gigabytes_f64(),
            node.liveness.as_wire_integer(),
            node.metrics.cpu_utilization.as_percent_f64(),
            node.metrics.ram_usage.as_megabytes_f64(),
        ));
    }
    text.push_str("]}");
    text
}
