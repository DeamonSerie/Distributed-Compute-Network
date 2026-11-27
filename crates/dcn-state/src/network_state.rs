//! The concurrent state store.

use std::fmt;

use dcn_base::ids::NodeId;
use dcn_base::ids::TaskId;
use dcn_base::measures::TimestampMillis;
use dcn_base::task_status::TaskStatus;
use dcn_model::node::ComputeNode;
use dcn_model::node::NodeSnapshot;
use dcn_model::task::ComputeTask;
use dcn_model::task::TaskSnapshot;
use dcn_runtime::locking::Lock;
use dcn_runtime::logging::LogComponent;
use dcn_runtime::logging::Logger;

use crate::error::StateError;
use crate::outcome::HeartbeatRecording;
use crate::stats::ClusterStats;
use crate::tables::NetworkTables;

/// The logger used for state-table capacity problems.
fn state_logger() -> Logger {
    Logger::for_component(LogComponent::State)
}

/// A concurrent node/task table. All methods take a short lock and return owned
/// data, so no caller holds a reference across another mutation.
pub struct NetworkState {
    tables: Lock<NetworkTables>,
}

impl NetworkState {
    pub fn new() -> NetworkState {
        NetworkState {
            tables: Lock::new(NetworkTables::new()),
        }
    }

    pub fn node_count(&self) -> usize {
        self.tables.lock().nodes.len()
    }

    pub fn alive_node_count(&self) -> usize {
        self.tables
            .lock()
            .nodes
            .values()
            .filter(|node| node.is_alive())
            .count()
    }

    pub fn task_count(&self) -> usize {
        self.tables.lock().tasks.len()
    }

    pub fn add_node(&self, node: ComputeNode) -> std::result::Result<(), StateError> {
        self.tables.lock().insert_node(node)
    }

    pub fn upsert_node(&self, node: ComputeNode) -> HeartbeatRecording {
        let mut tables = self.tables.lock();
        let recording = if tables.nodes.contains_key(node.node_id.as_text().as_str()) {
            HeartbeatRecording::RefreshedExisting
        } else {
            HeartbeatRecording::NewNode
        };
        let node_id = node.node_id.as_text();
        if let Err(error) = tables.insert_node(node) {
            state_logger().warn(format_args!(
                "could not record node {}: {}",
                node_id,
                error.message()
            ));
        }
        recording
    }

    pub fn record_heartbeat(
        &self,
        node_id: NodeId,
        node: ComputeNode,
    ) -> HeartbeatRecording {
        let recording = if self.tables.lock().nodes.contains_key(node_id.as_text().as_str()) {
            HeartbeatRecording::RefreshedExisting
        } else {
            HeartbeatRecording::NewNode
        };
        let mut tables = self.tables.lock();
        let label = node_id.as_text();
        if let Err(error) = tables.insert_node(node) {
            state_logger().warn(format_args!(
                "could not record heartbeat for node {}: {}",
                label,
                error.message()
            ));
        }
        recording
    }

    pub fn remove_node(&self, node_id: &NodeId) -> bool {
        let mut tables = self.tables.lock();
        let present = tables.nodes.contains_key(node_id.as_text().as_str());
        tables.remove_node(node_id);
        present
    }

    pub fn get_node(&self, node_id: &NodeId) -> Option<ComputeNode> {
        self.tables.lock().get_node(node_id).cloned()
    }

    pub fn get_task(&self, task_id: &TaskId) -> Option<ComputeTask> {
        self.tables.lock().get_task(task_id).cloned()
    }

    pub fn update_node(&self, node_id: &NodeId, node: ComputeNode) -> bool {
        let mut tables = self.tables.lock();
        if tables.get_node(node_id).is_none() {
            return false;
        }
        tables.remove_node(node_id);
        if let Err(error) = tables.insert_node(node) {
            state_logger().warn(format_args!(
                "could not update node {}: {}",
                node_id.as_text(),
                error.message()
            ));
        }
        true
    }

    pub fn set_node_resources(&self, node_id: &NodeId, resources: dcn_model::resources::NodeResources) -> bool {
        let mut tables = self.tables.lock();
        let node = match tables.get_node_mut(node_id) {
            Some(node) => node,
            None => return false,
        };
        node.resources = resources;
        true
    }

    pub fn set_node_liveness(&self, node_id: &NodeId, alive: bool) -> bool {
        let mut tables = self.tables.lock();
        let node = match tables.get_node_mut(node_id) {
            Some(node) => node,
            None => return false,
        };
        node.liveness = if alive {
            dcn_model::node::NodeLiveness::Alive
        } else {
            dcn_model::node::NodeLiveness::MarkedDead
        };
        true
    }

    pub fn set_node_heartbeat(&self, node_id: &NodeId, now: TimestampMillis) -> bool {
        let mut tables = self.tables.lock();
        let node = match tables.get_node_mut(node_id) {
            Some(node) => node,
            None => return false,
        };
        node.last_heartbeat = now;
        node.liveness = dcn_model::node::NodeLiveness::Alive;
        true
    }

    pub fn add_task(&self, task: ComputeTask) -> std::result::Result<(), StateError> {
        self.tables.lock().insert_task(task)
    }

    pub fn update_task_status(&self, task_id: &TaskId, status: TaskStatus) -> bool {
        let mut tables = self.tables.lock();
        let task = match tables.get_task_mut(task_id) {
            Some(task) => task,
            None => return false,
        };
        task.status = status;
        true
    }

    pub fn assign_task(&self, task_id: &TaskId, node_id: &NodeId, now: TimestampMillis) -> bool {
        let mut tables = self.tables.lock();
        let task = match tables.get_task_mut(task_id) {
            Some(task) => task,
            None => return false,
        };
        task.assignment = dcn_model::task::AssignmentState::AssignedTo(node_id.clone());
        task.execution = dcn_model::task::ExecutionWindow::RunningSince(now);
        task.status = TaskStatus::Assigned;
        true
    }

    pub fn settle_task(
        &self,
        task_id: &TaskId,
        outcome: dcn_model::task::TaskOutcome,
        now: TimestampMillis,
    ) -> bool {
        let mut tables = self.tables.lock();
        let task = match tables.get_task_mut(task_id) {
            Some(task) => task,
            None => return false,
        };
        task.outcome = outcome;
        task.status = task.outcome.status();
        task.execution = dcn_model::task::ExecutionWindow::FinishedAt(now);
        true
    }

    /// Replaces the target selection on every queued task and returns how many
    /// were changed. Used by the admin `set-targets` command.
    pub fn set_queued_task_targets(&self, selection: &dcn_model::task::TargetSelection) -> usize {
        let mut tables = self.tables.lock();
        let mut updated = 0;
        for task in tables.tasks.values_mut() {
            if task.status.is_queued() {
                task.target_nodes = selection.clone();
                updated += 1;
            }
        }
        updated
    }

    pub fn requeue_task(&self, task_id: &TaskId) -> bool {
        let mut tables = self.tables.lock();
        let task = match tables.get_task_mut(task_id) {
            Some(task) => task,
            None => return false,
        };
        task.assignment = dcn_model::task::AssignmentState::Unassigned;
        task.execution = dcn_model::task::ExecutionWindow::NotStarted;
        task.status = TaskStatus::Queued;
        task.outcome = dcn_model::task::TaskOutcome::Pending;
        true
    }

    pub fn remove_task(&self, task_id: &TaskId) -> bool {
        let mut tables = self.tables.lock();
        let present = tables.tasks.contains_key(task_id.as_text().as_str());
        tables.remove_task(task_id);
        present
    }

    pub fn node_snapshot(&self) -> NodeSnapshot {
        self.tables.lock().nodes_snapshot()
    }

    pub fn task_snapshot(&self) -> TaskSnapshot {
        self.tables.lock().tasks_snapshot()
    }

    pub fn tasks_for_node(&self, node_id: &NodeId) -> Vec<TaskId> {
        self.tables
            .lock()
            .tasks_snapshot()
            .assigned_to(node_id)
            .iter()
            .map(|task| task.id.clone())
            .collect()
    }

    pub fn reassign_tasks_from_dead_node(&self, dead_node_id: &NodeId) -> Vec<TaskId> {
        let mut reassigned = Vec::new();
        let mut tables = self.tables.lock();
        let task_ids: Vec<TaskId> = tables
            .tasks
            .values()
            .filter(|task| task.is_assigned_to(dead_node_id))
            .map(|task| task.id.clone())
            .collect();
        for task_id in task_ids.iter() {
            if let Some(task) = tables.get_task_mut(task_id) {
                task.assignment = dcn_model::task::AssignmentState::Unassigned;
                task.execution = dcn_model::task::ExecutionWindow::NotStarted;
                task.status = TaskStatus::Queued;
                task.outcome = dcn_model::task::TaskOutcome::Pending;
                reassigned.push(task_id.clone());
            }
        }
        reassigned
    }

    pub fn cleanup_dead_nodes(
        &self,
        now: TimestampMillis,
        timeout: dcn_base::measures::TimeoutMillis,
    ) -> Vec<NodeId> {
        let mut removed = Vec::new();
        let mut tables = self.tables.lock();
        let deadline = now.as_i64() - timeout.as_u64() as i64;
        let dead: Vec<NodeId> = tables
            .nodes
            .values()
            .filter(|node| node.last_heartbeat.as_i64() < deadline)
            .map(|node| node.node_id.clone())
            .collect();
        for node_id in dead.iter() {
            tables.remove_node(node_id);
            removed.push(node_id.clone());
        }
        removed
    }

    pub fn replace_all(&self, nodes: NodeSnapshot, tasks: TaskSnapshot) {
        let mut tables = self.tables.lock();
        tables.nodes.clear();
        tables.tasks.clear();
        let mut rejected_nodes: usize = 0;
        for node in nodes.nodes.into_iter() {
            if tables.insert_node(node).is_err() {
                rejected_nodes += 1;
            }
        }
        let mut rejected_tasks: usize = 0;
        for task in tasks.tasks.into_iter() {
            if tables.insert_task(task).is_err() {
                rejected_tasks += 1;
            }
        }
        if rejected_nodes > 0 {
            state_logger().warn(format_args!(
                "dropped {} node(s) restoring the snapshot: node table is full",
                rejected_nodes
            ));
        }
        if rejected_tasks > 0 {
            state_logger().warn(format_args!(
                "dropped {} task(s) restoring the snapshot: task table is full",
                rejected_tasks
            ));
        }
    }

    pub fn cluster_stats(&self, network_metrics: dcn_model::metrics::SystemMetrics) -> ClusterStats {
        let snapshot = self.node_snapshot();
        let tasks = self.task_snapshot();
        ClusterStats::new(&snapshot, &tasks, network_metrics)
    }

    /// The capacity the scheduler sees: the sum of every alive node's resources.
    pub fn cluster_capacity(&self) -> dcn_model::capacity::NetworkCapacity {
        let snapshot = self.node_snapshot();
        let mut total_cpu: u32 = 0;
        let mut total_gpu: u32 = 0;
        let mut total_ram: u64 = 0;
        for node in snapshot.nodes.iter() {
            if !node.is_alive() {
                continue;
            }
            total_cpu = total_cpu.saturating_add(node.resources.total_cpu_cores.as_u32());
            total_gpu = total_gpu.saturating_add(node.resources.total_gpu_devices.as_u32());
            total_ram = total_ram.saturating_add(node.resources.total_ram.as_u64());
        }
        dcn_model::capacity::NetworkCapacity::new(
            dcn_base::measures::CpuCoreCount::new(total_cpu),
            dcn_base::measures::GpuDeviceCount::new(total_gpu),
            dcn_base::measures::RamKilobytes::new(total_ram),
        )
    }
}

impl fmt::Debug for NetworkState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NetworkState")
            .field("nodes", &self.node_count())
            .field("tasks", &self.task_count())
            .finish()
    }
}

impl Clone for NetworkState {
    fn clone(&self) -> Self {
        NetworkState {
            tables: self.tables.clone(),
        }
    }
}

impl PartialEq for NetworkState {
    fn eq(&self, other: &Self) -> bool {
        self.tables == other.tables
    }
}

impl Eq for NetworkState {}

impl std::hash::Hash for NetworkState {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.tables.hash(state);
    }
}

impl Default for NetworkState {
    fn default() -> Self {
        NetworkState::new()
    }
}

#[cfg(test)]
mod tests {
    use super::NetworkState;
    use dcn_base::bytes::BytePayload;
    use dcn_base::ids::NodeId;
    use dcn_base::ids::NodeIdList;
    use dcn_base::ids::TaskId;
    use dcn_base::measures::CpuCoreCount;
    use dcn_base::measures::GpuDeviceCount;
    use dcn_base::measures::PriorityLevel;
    use dcn_base::measures::RamKilobytes;
    use dcn_base::measures::TimestampMillis;
    use dcn_base::measures::TimeoutMillis;
    use dcn_base::task_status::TaskStatus;
    use dcn_model::requirements::TaskResourceRequirements;
    use dcn_model::task::ComputeTask;
    use dcn_model::task::TargetSelection;

    fn queued(id: &str) -> ComputeTask {
        ComputeTask::queued(
            TaskId::from_text(id),
            BytePayload::from_slice(b"hi"),
            TaskResourceRequirements::new(
                CpuCoreCount::new(1),
                GpuDeviceCount::ZERO,
                RamKilobytes::new(64),
            ),
            TimeoutMillis::new(1000),
            PriorityLevel::new(5),
            TimestampMillis::new(1),
        )
    }

    #[test]
    fn targets_only_touch_queued_tasks() {
        let state = NetworkState::new();
        state.add_task(queued("queued")).unwrap();
        let mut assigned = queued("assigned");
        assigned.status = TaskStatus::Assigned;
        state.add_task(assigned).unwrap();

        let mut list = NodeIdList::empty();
        list.push(NodeId::from_text("n1"));
        let selection = TargetSelection::OnlyNodes(list);
        let updated = state.set_queued_task_targets(&selection);

        assert_eq!(updated, 1);
        let queued_task = state.get_task(&TaskId::from_text("queued")).unwrap();
        assert_eq!(queued_task.target_nodes, selection);
        let assigned_task = state.get_task(&TaskId::from_text("assigned")).unwrap();
        assert_eq!(assigned_task.target_nodes, TargetSelection::AnyNode);
    }
}
