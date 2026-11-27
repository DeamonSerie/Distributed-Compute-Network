//! Scheduling failures.

use std::fmt;

/// What can go wrong while planning.
pub enum SchedulerError {
    /// A task id was empty or malformed.
    InvalidTask { detail: String },
    /// No node could be found for the task.
    NoCandidate { task_id: String },
}

impl SchedulerError {
    pub fn message(&self) -> String {
        match self {
            SchedulerError::InvalidTask { detail } => detail.clone(),
            SchedulerError::NoCandidate { task_id } => {
                format!("no suitable node for task {}", task_id)
            }
        }
    }
}

impl fmt::Debug for SchedulerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SchedulerError({:?})", self.message())
    }
}

impl fmt::Display for SchedulerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for SchedulerError {
    fn clone(&self) -> Self {
        match self {
            SchedulerError::InvalidTask { detail } => SchedulerError::InvalidTask {
                detail: detail.clone(),
            },
            SchedulerError::NoCandidate { task_id } => SchedulerError::NoCandidate {
                task_id: task_id.clone(),
            },
        }
    }
}

impl PartialEq for SchedulerError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for SchedulerError {}

impl std::hash::Hash for SchedulerError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for SchedulerError {
    fn default() -> Self {
        SchedulerError::InvalidTask {
            detail: String::new(),
        }
    }
}

impl std::error::Error for SchedulerError {}
