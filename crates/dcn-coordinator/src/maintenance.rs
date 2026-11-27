//! Maintenance loop: cleanup, scheduling, rebalancing, persistence.

use std::thread;
use std::time::Duration;

use dcn_scheduler::Scheduler;

use crate::coordinator::Coordinator;

pub fn run(coordinator: Coordinator) {
    let logger = dcn_runtime::logging::Logger::for_component(dcn_runtime::logging::LogComponent::Coordinator);
    let interval = Duration::from_millis(2000);
    loop {
        thread::sleep(interval);
        let now = coordinator.now();

        // Mark timed-out tasks.
        let timed_out = Scheduler::find_timed_out_tasks(&coordinator.state, now);
        for task in timed_out.iter() {
            coordinator.state.settle_task(
                &task.task_id,
                dcn_model::task::TaskOutcome::TimedOut,
                now,
            );
            if let Some(task) = coordinator.state.get_task(&task.task_id) {
                if let Err(error) = coordinator.store.persist_task(&task) {
                    logger.warn(format_args!("could not persist timed-out task: {}", error.message()));
                }
            }
        }

        // Plan and apply placements for queued tasks.
        let placements = Scheduler::plan_pending_tasks(&coordinator.state, now);
        for placement in placements.placements.iter() {
            let task = match coordinator.state.get_task(&placement.task_id) {
                Some(task) => task,
                None => continue,
            };
            coordinator.state.assign_task(&placement.task_id, &placement.node_id, now);
            if let Some(updated) = coordinator.state.get_task(&placement.task_id) {
                if let Err(error) = coordinator.store.persist_task(&updated) {
                    logger.warn(format_args!("could not persist assigned task: {}", error.message()));
                }
            }
            // Notify the worker over its connection.
            let assignment = dcn_protocol::messages::TaskAssignmentRequest::new(
                task.id.clone(),
                task.payload.clone(),
                dcn_protocol::messages::TaskRequestResources::from_requirements(&task.requirements()),
                task.timeout,
            );
            let payload = dcn_protocol::serialization::MessageCodec::encode_task_assignment(&assignment);
            let envelope = dcn_protocol::messages::MessageEnvelope::new(
                dcn_base::message_type::MessageType::TaskAssignment,
                dcn_base::ids::SenderId::from_text(dcn_base::constants::COORDINATOR_SENDER_NAME),
                now,
                payload,
            );
            let encoded = dcn_protocol::serialization::MessageCodec::encode_envelope(&envelope);
            if let Err(error) = coordinator.registry.send_frame(&placement.node_id, &encoded) {
                logger.warn(format_args!(
                    "could not deliver task {} to {}: {}",
                    placement.task_id,
                    placement.node_id,
                    error.message()
                ));
            }
        }

        // Cleanup dead nodes.
        let timeout = coordinator.config.heartbeat_timeout;
        let removed = coordinator.state.cleanup_dead_nodes(now, timeout);
        for node_id in removed.iter() {
            logger.info(format_args!("node {} timed out and was removed", node_id));
            let reassigned = coordinator.state.reassign_tasks_from_dead_node(node_id);
            for task_id in reassigned.iter() {
                if let Some(task) = coordinator.state.get_task(task_id) {
                    if let Err(error) = coordinator.store.persist_task(&task) {
                        logger.warn(format_args!("could not persist reassigned task: {}", error.message()));
                    }
                }
            }
            coordinator.registry.unregister(node_id);
        }

        // Rebalance.
        let requeue = Scheduler::rebalance_plan(&coordinator.state);
        for task_id in requeue.iter() {
            coordinator.state.requeue_task(task_id);
            if let Some(task) = coordinator.state.get_task(task_id) {
                if let Err(error) = coordinator.store.persist_task(&task) {
                    logger.warn(format_args!("could not persist requeued task: {}", error.message()));
                }
            }
        }

        // Persist network snapshot.
        let snapshot = coordinator.state.node_snapshot();
        let tasks = coordinator.state.task_snapshot();
        let network_state = dcn_persistence::PersistedNetworkState::new(
            snapshot.len() as u32,
            tasks.len() as u32,
            now,
        );
        if let Err(error) = coordinator.store.persist_network_state(&network_state) {
            logger.warn(format_args!("could not persist network state: {}", error.message()));
        }
    }
}
