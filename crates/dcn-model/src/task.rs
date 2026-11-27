//! The unit of work: a task and its lifecycle types.
//!
//! `types.Task`'s nullable fields become `TargetSelection`, `AssignmentState`,
//! `ExecutionWindow` and `TaskOutcome`, so no `Option` has to carry domain
//! meaning.

use std::fmt;

use dcn_base::bytes::BytePayload;
use dcn_base::ids::NodeId;
use dcn_base::ids::NodeIdList;
use dcn_base::ids::TaskId;
use dcn_base::measures::CpuCoreCount;
use dcn_base::measures::ExecutionMillis;
use dcn_base::measures::GpuDeviceCount;
use dcn_base::measures::PriorityLevel;
use dcn_base::measures::RamKilobytes;
use dcn_base::measures::TimeoutMillis;
use dcn_base::measures::TimestampMillis;
use dcn_base::task_status::TaskStatus;

use crate::requirements::TaskResourceRequirements;

/// Which nodes a task is allowed to run on. Zig used `?[][]const u8`.
pub enum TargetSelection {
    AnyNode,
    OnlyNodes(NodeIdList),
}

impl TargetSelection {
    pub fn none() -> TargetSelection {
        TargetSelection::AnyNode
    }

    pub fn permits(&self, node_id: &NodeId) -> bool {
        match self {
            TargetSelection::AnyNode => true,
            TargetSelection::OnlyNodes(list) => list.contains(node_id),
        }
    }

    pub fn is_restricted(&self) -> bool {
        matches!(self, TargetSelection::OnlyNodes(_))
    }
}

impl fmt::Debug for TargetSelection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TargetSelection::AnyNode => write!(f, "TargetSelection::AnyNode"),
            TargetSelection::OnlyNodes(list) => {
                write!(f, "TargetSelection::OnlyNodes({:?})", list)
            }
        }
    }
}

impl Clone for TargetSelection {
    fn clone(&self) -> Self {
        match self {
            TargetSelection::AnyNode => TargetSelection::AnyNode,
            TargetSelection::OnlyNodes(list) => TargetSelection::OnlyNodes(list.clone()),
        }
    }
}

impl PartialEq for TargetSelection {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (TargetSelection::AnyNode, TargetSelection::AnyNode) => true,
            (TargetSelection::OnlyNodes(left), TargetSelection::OnlyNodes(right)) => left == right,
            _ => false,
        }
    }
}

impl Eq for TargetSelection {}

impl std::hash::Hash for TargetSelection {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            TargetSelection::AnyNode => 0u8.hash(state),
            TargetSelection::OnlyNodes(list) => {
                1u8.hash(state);
                list.hash(state);
            }
        }
    }
}

impl Default for TargetSelection {
    fn default() -> Self {
        TargetSelection::AnyNode
    }
}

/// Where a task has been placed. Zig used `?[]const u8`.
pub enum AssignmentState {
    Unassigned,
    AssignedTo(NodeId),
}

impl AssignmentState {
    pub fn node_id(&self) -> Option<&NodeId> {
        match self {
            AssignmentState::Unassigned => None,
            AssignmentState::AssignedTo(node_id) => Some(node_id),
        }
    }

    pub fn is_assigned(&self) -> bool {
        matches!(self, AssignmentState::AssignedTo(_))
    }

    pub fn node_id_or_default(&self) -> NodeId {
        match self {
            AssignmentState::Unassigned => NodeId::default(),
            AssignmentState::AssignedTo(node_id) => node_id.clone(),
        }
    }
}

impl fmt::Debug for AssignmentState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AssignmentState::Unassigned => write!(f, "AssignmentState::Unassigned"),
            AssignmentState::AssignedTo(node_id) => {
                write!(f, "AssignmentState::AssignedTo({})", node_id)
            }
        }
    }
}

impl Clone for AssignmentState {
    fn clone(&self) -> Self {
        match self {
            AssignmentState::Unassigned => AssignmentState::Unassigned,
            AssignmentState::AssignedTo(node_id) => AssignmentState::AssignedTo(node_id.clone()),
        }
    }
}

impl PartialEq for AssignmentState {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (AssignmentState::Unassigned, AssignmentState::Unassigned) => true,
            (AssignmentState::AssignedTo(left), AssignmentState::AssignedTo(right)) => left == right,
            _ => false,
        }
    }
}

impl Eq for AssignmentState {}

impl std::hash::Hash for AssignmentState {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            AssignmentState::Unassigned => 0u8.hash(state),
            AssignmentState::AssignedTo(node_id) => {
                1u8.hash(state);
                node_id.hash(state);
            }
        }
    }
}

impl Default for AssignmentState {
    fn default() -> Self {
        AssignmentState::Unassigned
    }
}

/// Where a task is in time. Zig used `?i64` for `started_at`/`completed_at`.
pub enum ExecutionWindow {
    NotStarted,
    RunningSince(TimestampMillis),
    FinishedAt(TimestampMillis),
}

impl ExecutionWindow {
    pub fn started_at(&self) -> Option<TimestampMillis> {
        match self {
            ExecutionWindow::NotStarted => None,
            ExecutionWindow::RunningSince(started) => Some(*started),
            ExecutionWindow::FinishedAt(finished) => Some(*finished),
        }
    }

    pub fn completed_at(&self) -> Option<TimestampMillis> {
        match self {
            ExecutionWindow::FinishedAt(finished) => Some(*finished),
            _ => None,
        }
    }

    pub fn is_running(&self) -> bool {
        matches!(self, ExecutionWindow::RunningSince(_))
    }

    pub fn is_finished(&self) -> bool {
        matches!(self, ExecutionWindow::FinishedAt(_))
    }
}

impl fmt::Debug for ExecutionWindow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExecutionWindow::NotStarted => write!(f, "ExecutionWindow::NotStarted"),
            ExecutionWindow::RunningSince(started) => {
                write!(f, "ExecutionWindow::RunningSince({})", started)
            }
            ExecutionWindow::FinishedAt(finished) => {
                write!(f, "ExecutionWindow::FinishedAt({})", finished)
            }
        }
    }
}

impl Clone for ExecutionWindow {
    fn clone(&self) -> Self {
        match self {
            ExecutionWindow::NotStarted => ExecutionWindow::NotStarted,
            ExecutionWindow::RunningSince(started) => ExecutionWindow::RunningSince(*started),
            ExecutionWindow::FinishedAt(finished) => ExecutionWindow::FinishedAt(*finished),
        }
    }
}

impl Copy for ExecutionWindow {}

impl PartialEq for ExecutionWindow {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ExecutionWindow::NotStarted, ExecutionWindow::NotStarted) => true,
            (ExecutionWindow::RunningSince(left), ExecutionWindow::RunningSince(right)) => {
                left == right
            }
            (ExecutionWindow::FinishedAt(left), ExecutionWindow::FinishedAt(right)) => left == right,
            _ => false,
        }
    }
}

impl Eq for ExecutionWindow {}

impl std::hash::Hash for ExecutionWindow {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            ExecutionWindow::NotStarted => 0u8.hash(state),
            ExecutionWindow::RunningSince(started) => {
                1u8.hash(state);
                started.hash(state);
            }
            ExecutionWindow::FinishedAt(finished) => {
                2u8.hash(state);
                finished.hash(state);
            }
        }
    }
}

impl Default for ExecutionWindow {
    fn default() -> Self {
        ExecutionWindow::NotStarted
    }
}

/// What running a task produced. Zig kept `result: ?[]const u8` plus a status.
pub enum TaskOutcome {
    Pending,
    Succeeded {
        result: BytePayload,
        execution_time: ExecutionMillis,
    },
    Failed {
        message: BytePayload,
        execution_time: ExecutionMillis,
    },
    TimedOut,
    Cancelled,
}

impl TaskOutcome {
    pub fn result_payload(&self) -> Option<&BytePayload> {
        match self {
            TaskOutcome::Succeeded { result, .. } => Some(result),
            TaskOutcome::Failed { message, .. } => Some(message),
            _ => None,
        }
    }

    pub fn execution_time(&self) -> ExecutionMillis {
        match self {
            TaskOutcome::Succeeded { execution_time, .. } => *execution_time,
            TaskOutcome::Failed { execution_time, .. } => *execution_time,
            _ => ExecutionMillis::ZERO,
        }
    }

    /// Map an outcome onto the lifecycle status it implies.
    pub fn status(&self) -> TaskStatus {
        match self {
            TaskOutcome::Pending => TaskStatus::Running,
            TaskOutcome::Succeeded { .. } => TaskStatus::Completed,
            TaskOutcome::Failed { .. } => TaskStatus::Failed,
            TaskOutcome::TimedOut => TaskStatus::TimedOut,
            TaskOutcome::Cancelled => TaskStatus::Cancelled,
        }
    }

    pub fn is_settled(&self) -> bool {
        !matches!(self, TaskOutcome::Pending)
    }
}

impl fmt::Debug for TaskOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskOutcome::Pending => write!(f, "TaskOutcome::Pending"),
            TaskOutcome::Succeeded {
                result,
                execution_time,
            } => f
                .debug_struct("TaskOutcome::Succeeded")
                .field("result", result)
                .field("execution_time", execution_time)
                .finish(),
            TaskOutcome::Failed {
                message,
                execution_time,
            } => f
                .debug_struct("TaskOutcome::Failed")
                .field("message", message)
                .field("execution_time", execution_time)
                .finish(),
            TaskOutcome::TimedOut => write!(f, "TaskOutcome::TimedOut"),
            TaskOutcome::Cancelled => write!(f, "TaskOutcome::Cancelled"),
        }
    }
}

impl Clone for TaskOutcome {
    fn clone(&self) -> Self {
        match self {
            TaskOutcome::Pending => TaskOutcome::Pending,
            TaskOutcome::Succeeded {
                result,
                execution_time,
            } => TaskOutcome::Succeeded {
                result: result.clone(),
                execution_time: *execution_time,
            },
            TaskOutcome::Failed {
                message,
                execution_time,
            } => TaskOutcome::Failed {
                message: message.clone(),
                execution_time: *execution_time,
            },
            TaskOutcome::TimedOut => TaskOutcome::TimedOut,
            TaskOutcome::Cancelled => TaskOutcome::Cancelled,
        }
    }
}

impl PartialEq for TaskOutcome {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (TaskOutcome::Pending, TaskOutcome::Pending) => true,
            (
                TaskOutcome::Succeeded {
                    result: left_result,
                    execution_time: left_time,
                },
                TaskOutcome::Succeeded {
                    result: right_result,
                    execution_time: right_time,
                },
            ) => left_result == right_result && left_time == right_time,
            (
                TaskOutcome::Failed {
                    message: left_message,
                    execution_time: left_time,
                },
                TaskOutcome::Failed {
                    message: right_message,
                    execution_time: right_time,
                },
            ) => left_message == right_message && left_time == right_time,
            (TaskOutcome::TimedOut, TaskOutcome::TimedOut) => true,
            (TaskOutcome::Cancelled, TaskOutcome::Cancelled) => true,
            _ => false,
        }
    }
}

impl Eq for TaskOutcome {}

impl std::hash::Hash for TaskOutcome {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            TaskOutcome::Pending => 0u8.hash(state),
            TaskOutcome::Succeeded {
                result,
                execution_time,
            } => {
                1u8.hash(state);
                result.hash(state);
                execution_time.hash(state);
            }
            TaskOutcome::Failed {
                message,
                execution_time,
            } => {
                2u8.hash(state);
                message.hash(state);
                execution_time.hash(state);
            }
            TaskOutcome::TimedOut => 3u8.hash(state),
            TaskOutcome::Cancelled => 4u8.hash(state),
        }
    }
}

impl Default for TaskOutcome {
    fn default() -> Self {
        TaskOutcome::Pending
    }
}

/// One unit of distributed work.
pub struct ComputeTask {
    pub id: TaskId,
    pub payload: BytePayload,
    pub required_cpu_cores: CpuCoreCount,
    pub required_gpu_devices: GpuDeviceCount,
    pub required_ram: RamKilobytes,
    pub timeout: TimeoutMillis,
    pub priority: PriorityLevel,
    pub target_nodes: TargetSelection,
    pub created_at: TimestampMillis,
    pub assignment: AssignmentState,
    pub execution: ExecutionWindow,
    pub status: TaskStatus,
    pub outcome: TaskOutcome,
}

impl ComputeTask {
    /// A queued task with no placement yet, the state the coordinator creates.
    pub fn queued(
        id: TaskId,
        payload: BytePayload,
        requirements: TaskResourceRequirements,
        timeout: TimeoutMillis,
        priority: PriorityLevel,
        created_at: TimestampMillis,
    ) -> ComputeTask {
        ComputeTask {
            id,
            payload,
            required_cpu_cores: requirements.cpu_cores,
            required_gpu_devices: requirements.gpu_devices,
            required_ram: requirements.ram,
            timeout,
            priority,
            target_nodes: TargetSelection::AnyNode,
            created_at,
            assignment: AssignmentState::Unassigned,
            execution: ExecutionWindow::NotStarted,
            status: TaskStatus::Queued,
            outcome: TaskOutcome::Pending,
        }
    }

    pub fn requirements(&self) -> TaskResourceRequirements {
        TaskResourceRequirements::new(
            self.required_cpu_cores,
            self.required_gpu_devices,
            self.required_ram,
        )
    }

    pub fn assigned_to(&self) -> Option<&NodeId> {
        self.assignment.node_id()
    }

    pub fn is_assigned_to(&self, node_id: &NodeId) -> bool {
        match &self.assignment {
            AssignmentState::Unassigned => false,
            AssignmentState::AssignedTo(assigned) => assigned == node_id,
        }
    }

    /// The copy a worker receives: assigned to `node_id`, running, no outcome.
    pub fn assigned_copy(&self, node_id: &NodeId, now: TimestampMillis) -> ComputeTask {
        ComputeTask {
            id: self.id.clone(),
            payload: self.payload.clone(),
            required_cpu_cores: self.required_cpu_cores,
            required_gpu_devices: self.required_gpu_devices,
            required_ram: self.required_ram,
            timeout: self.timeout,
            priority: self.priority,
            target_nodes: self.target_nodes.clone(),
            created_at: self.created_at,
            assignment: AssignmentState::AssignedTo(node_id.clone()),
            execution: ExecutionWindow::RunningSince(now),
            status: TaskStatus::Assigned,
            outcome: TaskOutcome::Pending,
        }
    }

    /// Re-queues the task after a failure or an eviction.
    pub fn requeued(&self) -> ComputeTask {
        ComputeTask {
            id: self.id.clone(),
            payload: self.payload.clone(),
            required_cpu_cores: self.required_cpu_cores,
            required_gpu_devices: self.required_gpu_devices,
            required_ram: self.required_ram,
            timeout: self.timeout,
            priority: self.priority,
            target_nodes: self.target_nodes.clone(),
            created_at: self.created_at,
            assignment: AssignmentState::Unassigned,
            execution: ExecutionWindow::NotStarted,
            status: TaskStatus::Queued,
            outcome: TaskOutcome::Pending,
        }
    }

    /// Records a settled outcome, updating status and execution window.
    pub fn settled(&self, outcome: TaskOutcome, now: TimestampMillis) -> ComputeTask {
        ComputeTask {
            id: self.id.clone(),
            payload: self.payload.clone(),
            required_cpu_cores: self.required_cpu_cores,
            required_gpu_devices: self.required_gpu_devices,
            required_ram: self.required_ram,
            timeout: self.timeout,
            priority: self.priority,
            target_nodes: self.target_nodes.clone(),
            created_at: self.created_at,
            assignment: self.assignment.clone(),
            execution: ExecutionWindow::FinishedAt(now),
            status: outcome.status(),
            outcome,
        }
    }
}

impl fmt::Debug for ComputeTask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ComputeTask")
            .field("id", &self.id)
            .field("payload", &self.payload)
            .field("required_cpu_cores", &self.required_cpu_cores)
            .field("required_gpu_devices", &self.required_gpu_devices)
            .field("required_ram", &self.required_ram)
            .field("timeout", &self.timeout)
            .field("priority", &self.priority)
            .field("target_nodes", &self.target_nodes)
            .field("created_at", &self.created_at)
            .field("assignment", &self.assignment)
            .field("execution", &self.execution)
            .field("status", &self.status)
            .field("outcome", &self.outcome)
            .finish()
    }
}

impl Clone for ComputeTask {
    fn clone(&self) -> Self {
        ComputeTask {
            id: self.id.clone(),
            payload: self.payload.clone(),
            required_cpu_cores: self.required_cpu_cores,
            required_gpu_devices: self.required_gpu_devices,
            required_ram: self.required_ram,
            timeout: self.timeout,
            priority: self.priority,
            target_nodes: self.target_nodes.clone(),
            created_at: self.created_at,
            assignment: self.assignment.clone(),
            execution: self.execution,
            status: self.status,
            outcome: self.outcome.clone(),
        }
    }
}

impl PartialEq for ComputeTask {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.payload == other.payload
            && self.required_cpu_cores == other.required_cpu_cores
            && self.required_gpu_devices == other.required_gpu_devices
            && self.required_ram == other.required_ram
            && self.timeout == other.timeout
            && self.priority == other.priority
            && self.target_nodes == other.target_nodes
            && self.created_at == other.created_at
            && self.assignment == other.assignment
            && self.execution == other.execution
            && self.status == other.status
            && self.outcome == other.outcome
    }
}

impl Eq for ComputeTask {}

impl std::hash::Hash for ComputeTask {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
        self.payload.hash(state);
        self.required_cpu_cores.hash(state);
        self.required_gpu_devices.hash(state);
        self.required_ram.hash(state);
        self.timeout.hash(state);
        self.priority.hash(state);
        self.target_nodes.hash(state);
        self.created_at.hash(state);
        self.assignment.hash(state);
        self.execution.hash(state);
        self.status.hash(state);
        self.outcome.hash(state);
    }
}

impl Default for ComputeTask {
    fn default() -> Self {
        ComputeTask {
            id: TaskId::default(),
            payload: BytePayload::default(),
            required_cpu_cores: CpuCoreCount::default(),
            required_gpu_devices: GpuDeviceCount::default(),
            required_ram: RamKilobytes::default(),
            timeout: TimeoutMillis::default(),
            priority: PriorityLevel::default(),
            target_nodes: TargetSelection::default(),
            created_at: TimestampMillis::default(),
            assignment: AssignmentState::default(),
            execution: ExecutionWindow::default(),
            status: TaskStatus::default(),
            outcome: TaskOutcome::default(),
        }
    }
}

/// A consistent, sorted view of the task table.
pub struct TaskSnapshot {
    pub tasks: Vec<ComputeTask>,
}

impl TaskSnapshot {
    pub fn empty() -> TaskSnapshot {
        TaskSnapshot { tasks: Vec::new() }
    }

    pub fn from_tasks(mut tasks: Vec<ComputeTask>) -> TaskSnapshot {
        tasks.sort_by(|left, right| left.id.cmp(&right.id));
        TaskSnapshot { tasks }
    }

    pub fn iter(&self) -> std::slice::Iter<'_, ComputeTask> {
        self.tasks.iter()
    }

    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    pub fn find(&self, task_id: &TaskId) -> Option<&ComputeTask> {
        self.tasks.iter().find(|task| &task.id == task_id)
    }

    pub fn assigned_to(&self, node_id: &NodeId) -> Vec<ComputeTask> {
        self.tasks
            .iter()
            .filter(|task| task.is_assigned_to(node_id))
            .cloned()
            .collect()
    }

    pub fn with_status(&self, status: TaskStatus) -> Vec<ComputeTask> {
        self.tasks
            .iter()
            .filter(|task| task.status == status)
            .cloned()
            .collect()
    }

    pub fn queued(&self) -> Vec<ComputeTask> {
        self.tasks
            .iter()
            .filter(|task| task.status.is_queued())
            .cloned()
            .collect()
    }

    pub fn active_count(&self) -> usize {
        self.tasks
            .iter()
            .filter(|task| task.status.is_in_flight())
            .count()
    }
}

impl fmt::Debug for TaskSnapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.tasks.iter()).finish()
    }
}

impl Clone for TaskSnapshot {
    fn clone(&self) -> Self {
        TaskSnapshot {
            tasks: self.tasks.clone(),
        }
    }
}

impl PartialEq for TaskSnapshot {
    fn eq(&self, other: &Self) -> bool {
        self.tasks == other.tasks
    }
}

impl Eq for TaskSnapshot {}

impl std::hash::Hash for TaskSnapshot {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.tasks.hash(state);
    }
}

impl Default for TaskSnapshot {
    fn default() -> Self {
        TaskSnapshot::empty()
    }
}
