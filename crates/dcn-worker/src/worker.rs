//! Worker entry point.

use std::net::TcpStream;
use std::sync::Arc;
use std::sync::Mutex;

use dcn_base::bytes::BytePayload;
use dcn_base::ids::SenderId;
use dcn_base::message_type::MessageType;
use dcn_config::Configuration;
use dcn_protocol::messages::MessageEnvelope;
use dcn_protocol::messages::NodeDiscoveryAnnouncement;
use dcn_protocol::serialization::MessageCodec;
use dcn_transport::tcp::TcpFrameReader;
use dcn_transport::tcp::TcpStreamIO;

use crate::beacon::run_beacon_loop;
use crate::error::WorkerError;
use crate::executor::TaskExecutor;
use crate::heartbeat::now_millis;
use crate::heartbeat::run_heartbeat_loop;
use crate::monitor::ResourceMonitor;

pub fn run_worker(config: Configuration) -> std::result::Result<(), WorkerError> {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Worker);
    logger.info(format_args!("Worker starting up..."));

    let monitor = ResourceMonitor::new(config.contribution, dcn_base::measures::PriorityLevel::NORMAL);
    logger.info(format_args!(
        "Detected {} cores, {} KB RAM, {} GPUs",
        monitor.total_cpu_cores().as_u32(),
        monitor.total_ram().as_u64(),
        monitor.total_gpu_devices().as_u32(),
    ));

    // Connect to coordinator.
    let address = format!("{}:{}", config.coordinator_host.as_str(), config.coordinator_port.as_u16());
    let stream = TcpStream::connect(address.as_str())
        .map_err(|error| WorkerError::ConnectionFailed {
            detail: error.to_string(),
        })?;
    logger.info(format_args!("Connected to coordinator at {}", address));
    let shared: Arc<Mutex<TcpStream>> = Arc::new(Mutex::new(stream));

    // Announce over the control plane so the coordinator registers this
    // connection for task delivery.
    let discovery = NodeDiscoveryAnnouncement::new(config.node_id.clone());
    let discovery_payload = MessageCodec::encode_node_discovery(&discovery);
    let discovery_envelope = MessageEnvelope::new(
        MessageType::NodeDiscovery,
        SenderId::from_text(config.node_id.as_text().as_str()),
        now_millis(),
        discovery_payload,
    );
    let encoded = MessageCodec::encode_envelope(&discovery_envelope);
    write_shared(&shared, &encoded)?;
    logger.info(format_args!("Node discovery sent"));

    // Announce over UDP as well: the coordinator replies with a state report.
    let beacon_config = config.clone();
    std::thread::spawn(move || run_beacon_loop(beacon_config));

    // Heartbeats are written from their own thread; the loop below is the only
    // reader of the socket.
    let heartbeat_stream = Arc::clone(&shared);
    let heartbeat_config = config.clone();
    let heartbeat_monitor = monitor.clone();
    std::thread::spawn(move || {
        run_heartbeat_loop(&heartbeat_config, &heartbeat_monitor, heartbeat_stream);
    });

    let reader_stream = match shared.lock() {
        Ok(guard) => guard.try_clone().map_err(|error| WorkerError::Io {
            detail: error.to_string(),
        })?,
        Err(_) => {
            return Err(WorkerError::Io {
                detail: String::from("poisoned connection"),
            })
        }
    };
    let mut reader = TcpFrameReader::new(reader_stream);

    loop {
        let frame = match reader.read_frame() {
            Ok(frame) => frame,
            Err(_) => break,
        };
        let envelope = match MessageCodec::decode_envelope(&frame) {
            Ok(envelope) => envelope,
            Err(error) => {
                logger.warn(format_args!("bad envelope from coordinator: {}", error.message()));
                continue;
            }
        };
        match envelope.message_type {
            MessageType::TaskAssignment => {
                let assignment = match MessageCodec::decode_task_assignment(&envelope.payload) {
                    Ok(assignment) => assignment,
                    Err(error) => {
                        logger.warn(format_args!("bad task assignment: {}", error.message()));
                        continue;
                    }
                };
                logger.info(format_args!("Received task {}", assignment.task_id));
                let report = TaskExecutor::build_result_report(assignment.task_id.clone(), &assignment.payload);
                let result_payload = MessageCodec::encode_task_result(&report);
                let result_envelope = MessageEnvelope::new(
                    MessageType::TaskResult,
                    SenderId::from_text(config.node_id.as_text().as_str()),
                    now_millis(),
                    result_payload,
                );
                let encoded = MessageCodec::encode_envelope(&result_envelope);
                if let Err(error) = write_shared(&shared, &encoded) {
                    logger.warn(format_args!("task result send failed: {}", error.message()));
                    break;
                }
            }
            MessageType::HeartbeatResponse => {
                match MessageCodec::decode_heartbeat_acknowledgement(&envelope.payload) {
                    Ok(ack) => logger.debug(format_args!("heartbeat acknowledged for {}", ack.node_id)),
                    Err(error) => logger.warn(format_args!("bad heartbeat ack: {}", error.message())),
                }
            }
            MessageType::NodeDiscoveryResponse => {
                match MessageCodec::decode_discovery_state(&envelope.payload) {
                    Ok(report) => logger.info(format_args!(
                        "coordinator reports {} nodes ({} alive), {} tasks",
                        report.node_count.as_u32(),
                        report.alive_count.as_u32(),
                        report.task_count.as_u32(),
                    )),
                    Err(error) => logger.warn(format_args!("bad discovery response: {}", error.message())),
                }
            }
            _ => {
                logger.warn(format_args!("unhandled message type {:?}", envelope.message_type));
            }
        }
    }
    logger.info(format_args!("Coordinator connection closed; worker stopping"));
    Ok(())
}

fn write_shared(
    stream: &Arc<Mutex<TcpStream>>,
    payload: &BytePayload,
) -> std::result::Result<(), WorkerError> {
    let mut guard = stream.lock().map_err(|_| WorkerError::Io {
        detail: String::from("poisoned connection"),
    })?;
    TcpStreamIO::write_frame(&mut guard, payload).map_err(|error| WorkerError::Io {
        detail: error.message(),
    })
}
