//! Task lifecycle state.

use std::fmt;

/// Where a task sits in its lifecycle.
pub enum TaskStatus {
    Created,
    Queued,
    Assigned,
    Running,
    Completed,
    Failed,
    TimedOut,
    Cancelled,
}

impl TaskStatus {
    pub fn to_wire_u8(self) -> u8 {
        match self {
            TaskStatus::Created => 1,
            TaskStatus::Queued => 2,
            TaskStatus::Assigned => 3,
            TaskStatus::Running => 4,
            TaskStatus::Completed => 5,
            TaskStatus::Failed => 6,
            TaskStatus::TimedOut => 7,
            TaskStatus::Cancelled => 8,
        }
    }

    pub fn from_wire_u8(byte: u8) -> Option<TaskStatus> {
        match byte {
            1 => Some(TaskStatus::Created),
            2 => Some(TaskStatus::Queued),
            3 => Some(TaskStatus::Assigned),
            4 => Some(TaskStatus::Running),
            5 => Some(TaskStatus::Completed),
            6 => Some(TaskStatus::Failed),
            7 => Some(TaskStatus::TimedOut),
            8 => Some(TaskStatus::Cancelled),
            _ => None,
        }
    }

    pub fn all() -> Vec<TaskStatus> {
        vec![
            TaskStatus::Created,
            TaskStatus::Queued,
            TaskStatus::Assigned,
            TaskStatus::Running,
            TaskStatus::Completed,
            TaskStatus::Failed,
            TaskStatus::TimedOut,
            TaskStatus::Cancelled,
        ]
    }

    /// Statuses the Zig state store treated as "in flight" when reassigning
    /// work off a dead node or rebalancing.
    pub fn is_in_flight(self) -> bool {
        matches!(self, TaskStatus::Assigned | TaskStatus::Running)
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            TaskStatus::Completed
                | TaskStatus::Failed
                | TaskStatus::TimedOut
                | TaskStatus::Cancelled
        )
    }

    pub fn is_queued(self) -> bool {
        matches!(self, TaskStatus::Queued)
    }

    pub fn as_label(self) -> &'static str {
        match self {
            TaskStatus::Created => "CREATED",
            TaskStatus::Queued => "QUEUED",
            TaskStatus::Assigned => "ASSIGNED",
            TaskStatus::Running => "RUNNING",
            TaskStatus::Completed => "COMPLETED",
            TaskStatus::Failed => "FAILED",
            TaskStatus::TimedOut => "TIMED_OUT",
            TaskStatus::Cancelled => "CANCELLED",
        }
    }
}

impl fmt::Debug for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TaskStatus::{}", self.as_label())
    }
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_label())
    }
}

impl Clone for TaskStatus {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for TaskStatus {}

impl PartialEq for TaskStatus {
    fn eq(&self, other: &Self) -> bool {
        self.to_wire_u8() == other.to_wire_u8()
    }
}

impl Eq for TaskStatus {}

impl std::hash::Hash for TaskStatus {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.to_wire_u8().hash(state);
    }
}

impl Default for TaskStatus {
    fn default() -> Self {
        TaskStatus::Created
    }
}

#[cfg(test)]
mod tests {
    use super::TaskStatus;

    #[test]
    fn wire_bytes_match_the_zig_enum_values() {
        assert_eq!(TaskStatus::Created.to_wire_u8(), 1);
        assert_eq!(TaskStatus::Queued.to_wire_u8(), 2);
        assert_eq!(TaskStatus::Assigned.to_wire_u8(), 3);
        assert_eq!(TaskStatus::Running.to_wire_u8(), 4);
        assert_eq!(TaskStatus::Completed.to_wire_u8(), 5);
        assert_eq!(TaskStatus::Failed.to_wire_u8(), 6);
        assert_eq!(TaskStatus::TimedOut.to_wire_u8(), 7);
        assert_eq!(TaskStatus::Cancelled.to_wire_u8(), 8);
        assert_eq!(TaskStatus::from_wire_u8(9), None);
    }

    #[test]
    fn lifecycle_predicates_agree() {
        assert!(TaskStatus::Running.is_in_flight());
        assert!(TaskStatus::Assigned.is_in_flight());
        assert!(!TaskStatus::Queued.is_in_flight());
        assert!(TaskStatus::TimedOut.is_terminal());
        assert!(!TaskStatus::Created.is_terminal());
    }
}
