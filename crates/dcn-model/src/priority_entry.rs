//! Queue entries: a waiting task and its urgency.

use std::fmt;

use dcn_base::ids::TaskId;
use dcn_base::measures::PriorityLevel;

/// A queue entry: a waiting task and how urgent it is.
pub struct TaskPriorityEntry {
    pub task_id: TaskId,
    pub priority: PriorityLevel,
}

impl TaskPriorityEntry {
    pub fn new(task_id: TaskId, priority: PriorityLevel) -> TaskPriorityEntry {
        TaskPriorityEntry { task_id, priority }
    }
}

impl fmt::Debug for TaskPriorityEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TaskPriorityEntry")
            .field("task_id", &self.task_id)
            .field("priority", &self.priority)
            .finish()
    }
}

impl Clone for TaskPriorityEntry {
    fn clone(&self) -> Self {
        TaskPriorityEntry {
            task_id: self.task_id.clone(),
            priority: self.priority,
        }
    }
}

impl PartialEq for TaskPriorityEntry {
    fn eq(&self, other: &Self) -> bool {
        self.task_id == other.task_id && self.priority == other.priority
    }
}

impl Eq for TaskPriorityEntry {}

impl std::hash::Hash for TaskPriorityEntry {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.task_id.hash(state);
        self.priority.hash(state);
    }
}

impl Default for TaskPriorityEntry {
    fn default() -> Self {
        TaskPriorityEntry {
            task_id: TaskId::default(),
            priority: PriorityLevel::default(),
        }
    }
}
