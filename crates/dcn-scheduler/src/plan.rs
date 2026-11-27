//! The planner itself.

use std::fmt;

use dcn_base::ids::NodeId;
use dcn_base::ids::TaskId;
use dcn_base::measures::ElapsedMillis;
use dcn_base::measures::TimestampMillis;
use dcn_base::task_status::TaskStatus;
use dcn_model::task::ComputeTask;
use dcn_state::NetworkState;
use crate::outcome::TaskPlacement;
use crate::outcome::TaskPlacementList;
use crate::outcome::TimedOutTask;

/// A stateless planner. Every method takes the state snapshot it needs.
pub struct Scheduler;

impl Scheduler {
    /// Score for a node hosting a task. Lower is better. The integer form the
    /// plan specified, so there is no floating point anywhere in the decision.
    ///
    /// `score = active_task_count * 5000 + ram_usage_ratio_bp * 3 / 10 + cpu_util_bp / 5`
    pub fn node_score(
        node: &dcn_model::node::ComputeNode,
        _task: &ComputeTask,
    ) -> i64 {
        let active = node.metrics.active_task_count.as_u32() as i64 * 5000;
        let ram_ratio_bp = node
            .metrics
            .ram_usage_ratio(node.resources.total_ram)
            .as_u32() as i64;
        let ram = ram_ratio_bp * 3 / 10;
        let cpu = node.metrics.cpu_utilization.as_u32() as i64 / 5;
        active + ram + cpu
    }

    /// Selects the best node for a task. Returns `None` when no candidate
    /// meets the resource floor or the target list excludes every live node.
    pub fn select_node_for_task(
        state: &NetworkState,
        task: &ComputeTask,
    ) -> Option<NodeId> {
        let snapshot = state.node_snapshot();
        let mut candidates: Vec<dcn_model::node::ComputeNode> = snapshot
            .nodes
            .into_iter()
            .filter(|node| node.is_alive())
            .filter(|node| {
                task.target_nodes.permits(&node.node_id)
            })
            .filter(|node| {
                node.resources.available_cpu_cores >= task.required_cpu_cores
                    && node.resources.available_gpu_devices >= task.required_gpu_devices
                    && node.resources.available_ram >= task.required_ram
            })
            .collect();

        // Stable ordering by node id before scoring, so ties break deterministically.
        candidates.sort_by(|left, right| left.node_id.cmp(&right.node_id));

        let mut best: Option<(i64, NodeId)> = None;
        for node in candidates.iter() {
            let score = Scheduler::node_score(node, task);
            match &best {
                None => best = Some((score, node.node_id.clone())),
                Some((best_score, _)) if score < *best_score => {
                    best = Some((score, node.node_id.clone()));
                }
                _ => {}
            }
        }
        best.map(|(_, node_id)| node_id)
    }

    /// True when the cluster as a whole has room for the task.
    pub fn can_schedule_task(state: &NetworkState, task: &ComputeTask) -> bool {
        let capacity = state.cluster_capacity();
        capacity.total_cpu_cores >= task.required_cpu_cores
            && capacity.total_gpu_devices >= task.required_gpu_devices
            && capacity.total_ram >= task.required_ram
    }

    /// Plans placements for every queued task, in priority order. Pure: returns
    /// the list; the caller mutates the state store and does the IO.
    pub fn plan_pending_tasks(
        state: &NetworkState,
        _now: TimestampMillis,
    ) -> TaskPlacementList {
        let task_snapshot = state.task_snapshot();
        let mut queued: Vec<ComputeTask> = task_snapshot
            .tasks
            .into_iter()
            .filter(|task| task.status.is_queued())
            .collect();
        // Priority first (lower number = higher priority), then task id.
        queued.sort_by(|left, right| {
            left.priority
                .cmp(&right.priority)
                .then_with(|| left.id.cmp(&right.id))
        });

        let mut placements = Vec::new();
        for task in queued.iter() {
            if let Some(node_id) = Scheduler::select_node_for_task(state, task) {
                placements.push(TaskPlacement::new(task.id.clone(), node_id));
            }
        }
        TaskPlacementList::from_placements(placements)
    }

    /// Tasks that have exceeded their timeout and should be marked timed out.
    pub fn find_timed_out_tasks(
        state: &NetworkState,
        now: TimestampMillis,
    ) -> Vec<TimedOutTask> {
        let task_snapshot = state.task_snapshot();
        let mut timed_out = Vec::new();
        for task in task_snapshot.tasks.iter() {
            if !task.status.is_in_flight() {
                continue;
            }
            let started = match task.execution.started_at() {
                Some(started) => started,
                None => continue,
            };
            let elapsed_ms = now.as_i64() - started.as_i64();
            if elapsed_ms < 0 {
                continue;
            }
            let elapsed = ElapsedMillis::new(elapsed_ms);
            if elapsed.as_i64() > task.timeout.as_u64() as i64 {
                timed_out.push(TimedOutTask::new(task.id.clone(), elapsed));
            }
        }
        timed_out.sort_by(|left, right| left.task_id.cmp(&right.task_id));
        timed_out
    }

    /// Tasks to re-queue when a node is removed or evicted. Returns the task
    /// ids; the caller updates the store.
    pub fn tasks_to_requeue_on_node_loss(
        state: &NetworkState,
        node_id: &NodeId,
    ) -> Vec<TaskId> {
        state.tasks_for_node(node_id)
    }

    /// Priority eviction: the lowest-priority running task that is less urgent
    /// than `task`, if any. Returns its id; the caller re-queues it.
    pub fn priority_eviction_candidate(
        state: &NetworkState,
        task: &ComputeTask,
    ) -> Option<TaskId> {
        if Scheduler::can_schedule_task(state, task) {
            return None;
        }
        let task_snapshot = state.task_snapshot();
        let mut best: Option<(u8, TaskId)> = None;
        for candidate in task_snapshot.tasks.iter() {
            if !candidate.status.is_in_flight() {
                continue;
            }
            if candidate.priority <= task.priority {
                continue;
            }
            // candidate is lower priority (higher number)
            match &best {
                None => best = Some((candidate.priority.as_u8(), candidate.id.clone())),
                Some((best_priority, _)) if candidate.priority.as_u8() < *best_priority => {
                    best = Some((candidate.priority.as_u8(), candidate.id.clone()));
                }
                _ => {}
            }
        }
        best.map(|(_, id)| id)
    }

    /// Rebalance plan: task ids to re-queue because their host is overloaded
    /// and a better host exists. Pure: returns ids only.
    pub fn rebalance_plan(state: &NetworkState) -> Vec<TaskId> {
        let snapshot = state.node_snapshot();
        let mut overloaded: Vec<NodeId> = Vec::new();
        let mut underutilized: Vec<NodeId> = Vec::new();
        for node in snapshot.nodes.iter() {
            if !node.is_alive() {
                continue;
            }
            let ram_ratio_bp = node
                .metrics
                .ram_usage_ratio(node.resources.total_ram)
                .as_u32();
            let cpu_bp = node.metrics.cpu_utilization.as_u32();
            if cpu_bp > 8000 || ram_ratio_bp > 8000 {
                overloaded.push(node.node_id.clone());
            } else if cpu_bp < 3000 && ram_ratio_bp < 3000 {
                underutilized.push(node.node_id.clone());
            }
        }
        if overloaded.is_empty() || underutilized.is_empty() {
            return Vec::new();
        }

        let mut to_requeue = Vec::new();
        let task_snapshot = state.task_snapshot();
        for node_id in overloaded.iter() {
            for task in task_snapshot.tasks.iter() {
                if !task.is_assigned_to(node_id) {
                    continue;
                }
                if task.status != TaskStatus::Queued && task.status != TaskStatus::Assigned {
                    continue;
                }
                if let Some(better) = Scheduler::select_node_for_task(state, task) {
                    if better != *node_id {
                        to_requeue.push(task.id.clone());
                    }
                }
            }
        }
        to_requeue.sort();
        to_requeue.dedup();
        to_requeue
    }
}

impl fmt::Debug for Scheduler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Scheduler")
    }
}

impl Clone for Scheduler {
    fn clone(&self) -> Self {
        Scheduler
    }
}

impl Copy for Scheduler {}

impl PartialEq for Scheduler {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for Scheduler {}

impl std::hash::Hash for Scheduler {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        0u8.hash(state);
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Scheduler
    }
}

#[cfg(test)]
mod tests {
    use super::Scheduler;
    use dcn_base::ids::NodeId;
    use dcn_base::ids::TaskId;
    use dcn_base::measures::CpuCoreCount;
    use dcn_base::measures::GpuDeviceCount;
    use dcn_base::measures::PriorityLevel;
    use dcn_base::measures::RamKilobytes;
    use dcn_base::measures::TimestampMillis;
    use dcn_base::measures::TimeoutMillis;
    use dcn_base::task_status::TaskStatus;
    use dcn_model::node::ComputeNode;
    use dcn_model::node::NodeLiveness;
    use dcn_model::requirements::TaskResourceRequirements;
    use dcn_model::resources::NodeResources;
    use dcn_model::task::ComputeTask;
    use dcn_state::NetworkState;

    fn make_node(id: &str, cpu: u32, ram_kb: u64, active: u32, cpu_util_bp: u32) -> ComputeNode {
        let node_id = NodeId::from_text(id);
        let resources = NodeResources::advertised(
            node_id.clone(),
            CpuCoreCount::new(cpu),
            GpuDeviceCount::ZERO,
            RamKilobytes::new(ram_kb),
            dcn_base::measures::ContributionBasisPoints::FULL,
            PriorityLevel::NORMAL,
        );
        let mut metrics = dcn_model::metrics::SystemMetrics::zeroed(node_id.clone());
        metrics.active_task_count = dcn_base::measures::ActiveTaskCount::new(active);
        metrics.cpu_utilization = dcn_base::measures::UtilizationBasisPoints::new(cpu_util_bp);
        metrics.ram_usage = RamKilobytes::new(ram_kb / 4);
        metrics.timestamp = TimestampMillis::new(1000);
        let mut node = ComputeNode::from_heartbeat(node_id, resources, metrics, TimestampMillis::new(1000));
        node.liveness = NodeLiveness::Alive;
        node
    }

    fn make_task(id: &str, cpu: u32, ram_kb: u64, priority: u8) -> ComputeTask {
        ComputeTask::queued(
            TaskId::from_text(id),
            dcn_base::bytes::BytePayload::empty(),
            TaskResourceRequirements::new(
                CpuCoreCount::new(cpu),
                GpuDeviceCount::ZERO,
                RamKilobytes::new(ram_kb),
            ),
            TimeoutMillis::new(5000),
            PriorityLevel::new(priority),
            TimestampMillis::new(100),
        )
    }

    #[test]
    fn picks_the_less_loaded_node() {
        let state = NetworkState::new();
        state.add_node(make_node("node-b", 4, 4 * 1024 * 1024, 0, 1000)).unwrap();
        state.add_node(make_node("node-a", 4, 4 * 1024 * 1024, 5, 8000)).unwrap();

        let task = make_task("t1", 1, 512 * 1024, 5);
        let chosen = Scheduler::select_node_for_task(&state, &task).unwrap();
        // node-b has fewer active tasks, so it wins.
        assert_eq!(chosen, NodeId::from_text("node-b"));
    }

    #[test]
    fn ties_break_by_node_id() {
        let state = NetworkState::new();
        state.add_node(make_node("node-z", 4, 4 * 1024 * 1024, 0, 0)).unwrap();
        state.add_node(make_node("node-a", 4, 4 * 1024 * 1024, 0, 0)).unwrap();

        let task = make_task("t1", 1, 512 * 1024, 5);
        let chosen = Scheduler::select_node_for_task(&state, &task).unwrap();
        assert_eq!(chosen, NodeId::from_text("node-a"));
    }

    #[test]
    fn dead_nodes_are_never_chosen() {
        let state = NetworkState::new();
        let mut dead = make_node("node-dead", 4, 4 * 1024 * 1024, 0, 0);
        dead.liveness = NodeLiveness::MarkedDead;
        state.add_node(dead).unwrap();
        let task = make_task("t1", 1, 512 * 1024, 5);
        assert!(Scheduler::select_node_for_task(&state, &task).is_none());
    }

    #[test]
    fn resource_floor_is_enforced() {
        let state = NetworkState::new();
        state.add_node(make_node("small", 1, 512 * 1024, 0, 0)).unwrap();
        let task = make_task("t1", 4, 512 * 1024, 5);
        assert!(Scheduler::select_node_for_task(&state, &task).is_none());
        assert!(!Scheduler::can_schedule_task(&state, &task));
    }

    #[test]
    fn plan_pending_tasks_returns_placements_sorted_by_task_id() {
        let state = NetworkState::new();
        state.add_node(make_node("node-a", 4, 4 * 1024 * 1024, 0, 0)).unwrap();
        state.add_task(make_task("t2", 1, 64 * 1024, 5)).unwrap();
        state.add_task(make_task("t1", 1, 64 * 1024, 3)).unwrap();

        let placements = Scheduler::plan_pending_tasks(&state, TimestampMillis::new(200));
        assert_eq!(placements.len(), 2);
        assert_eq!(placements.placements[0].task_id, TaskId::from_text("t1"));
        assert_eq!(placements.placements[1].task_id, TaskId::from_text("t2"));
    }

    #[test]
    fn timed_out_tasks_are_detected() {
        let state = NetworkState::new();
        state.add_node(make_node("node-a", 4, 4 * 1024 * 1024, 0, 0)).unwrap();
        let mut task = make_task("t1", 1, 64 * 1024, 5);
        task.status = TaskStatus::Running;
        task.execution = dcn_model::task::ExecutionWindow::RunningSince(TimestampMillis::new(100));
        task.timeout = TimeoutMillis::new(50);
        state.add_task(task).unwrap();

        let timed_out = Scheduler::find_timed_out_tasks(&state, TimestampMillis::new(200));
        assert_eq!(timed_out.len(), 1);
        assert_eq!(timed_out[0].task_id, TaskId::from_text("t1"));
    }

    #[test]
    fn priority_eviction_only_when_unschedulable() {
        let state = NetworkState::new();
        state.add_node(make_node("node-a", 4, 4 * 1024 * 1024, 0, 0)).unwrap();
        let mut running = make_task("running", 1, 64 * 1024, 7);
        running.status = TaskStatus::Running;
        running.execution = dcn_model::task::ExecutionWindow::RunningSince(TimestampMillis::new(10));
        state.add_task(running).unwrap();

        let urgent = make_task("urgent", 4, 4 * 1024 * 1024 + 1, 2);
        // Cluster too small for urgent, so eviction is considered.
        let candidate = Scheduler::priority_eviction_candidate(&state, &urgent);
        assert_eq!(candidate, Some(TaskId::from_text("running")));
    }

    #[test]
    fn rebalance_plan_is_empty_when_no_underutilized_node() {
        let state = NetworkState::new();
        state.add_node(make_node("node-a", 4, 4 * 1024 * 1024, 0, 9000)).unwrap();
        state.add_node(make_node("node-b", 4, 4 * 1024 * 1024, 0, 9000)).unwrap();
        assert!(Scheduler::rebalance_plan(&state).is_empty());
    }
}
