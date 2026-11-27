//! State store failures.

use std::fmt;

use dcn_base::measures::NodeCount;
use dcn_base::measures::TaskCount;

/// What can go wrong writing to the state store.
pub enum StateError {
    /// The node table is full (`MAX_NODES`).
    NodeLimitReached { limit: NodeCount },
    /// The task table is full (`MAX_TASKS`).
    TaskLimitReached { limit: TaskCount },
    /// A node id was empty or too long.
    InvalidNodeId { detail: String },
    /// A task id was empty or too long.
    InvalidTaskId { detail: String },
}

impl StateError {
    pub fn message(&self) -> String {
        match self {
            StateError::NodeLimitReached { limit } => {
                format!("node table is full ({} nodes)", limit.as_u32())
            }
            StateError::TaskLimitReached { limit } => {
                format!("task table is full ({} tasks)", limit.as_u32())
            }
            StateError::InvalidNodeId { detail } => detail.clone(),
            StateError::InvalidTaskId { detail } => detail.clone(),
        }
    }
}

impl fmt::Debug for StateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "StateError({:?})", self.message())
    }
}

impl fmt::Display for StateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for StateError {
    fn clone(&self) -> Self {
        match self {
            StateError::NodeLimitReached { limit } => StateError::NodeLimitReached {
                limit: *limit,
            },
            StateError::TaskLimitReached { limit } => StateError::TaskLimitReached {
                limit: *limit,
            },
            StateError::InvalidNodeId { detail } => StateError::InvalidNodeId {
                detail: detail.clone(),
            },
            StateError::InvalidTaskId { detail } => StateError::InvalidTaskId {
                detail: detail.clone(),
            },
        }
    }
}

impl PartialEq for StateError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for StateError {}

impl std::hash::Hash for StateError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for StateError {
    fn default() -> Self {
        StateError::InvalidNodeId {
            detail: String::new(),
        }
    }
}

impl std::error::Error for StateError {}
