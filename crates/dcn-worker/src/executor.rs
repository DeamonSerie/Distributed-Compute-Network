//! Task execution: the Zig executor XOR'd the payload bytes by their index.

use std::fmt;

use dcn_base::bytes::BytePayload;
use dcn_base::ids::TaskId;
use dcn_base::measures::ExecutionMillis;
use dcn_base::task_status::TaskStatus;
use dcn_protocol::messages::TaskResultReport;

/// Executes a task and produces a result payload.
pub struct TaskExecutor;

impl TaskExecutor {
    pub fn new() -> TaskExecutor {
        TaskExecutor
    }

    /// Runs the Zig transform: `result[i] = payload[i] ^ (i as u8)`.
    pub fn execute(_task_id: &TaskId, payload: &BytePayload) -> (TaskStatus, ExecutionMillis, BytePayload) {
        let start = std::time::Instant::now();
        let mut result = Vec::with_capacity(payload.len());
        for (index, byte) in payload.as_slice().iter().enumerate() {
            result.push(byte ^ (index as u8));
        }
        let elapsed = start.elapsed().as_millis() as u64;
        let status = if payload.is_empty() {
            TaskStatus::Failed
        } else {
            TaskStatus::Completed
        };
        (
            status,
            ExecutionMillis::new(elapsed),
            BytePayload::new(result),
        )
    }

    pub fn build_result_report(
        task_id: TaskId,
        payload: &BytePayload,
    ) -> TaskResultReport {
        let (status, execution_time, result) = TaskExecutor::execute(&task_id, payload);
        TaskResultReport::new(task_id, status, execution_time, result)
    }
}

impl fmt::Debug for TaskExecutor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TaskExecutor")
    }
}

impl Clone for TaskExecutor {
    fn clone(&self) -> Self {
        TaskExecutor
    }
}

impl Copy for TaskExecutor {}

impl PartialEq for TaskExecutor {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for TaskExecutor {}

impl std::hash::Hash for TaskExecutor {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        0u8.hash(state);
    }
}

impl Default for TaskExecutor {
    fn default() -> Self {
        TaskExecutor
    }
}
