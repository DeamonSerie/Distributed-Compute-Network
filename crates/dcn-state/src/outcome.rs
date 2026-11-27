//! Whether a heartbeat named a node the coordinator already knew.

use std::fmt;

/// The result of applying a heartbeat.
pub enum HeartbeatRecording {
    /// The heartbeat created a new node entry.
    NewNode,
    /// The heartbeat refreshed an existing node entry.
    RefreshedExisting,
}

impl HeartbeatRecording {
    pub fn is_new(self) -> bool {
        matches!(self, HeartbeatRecording::NewNode)
    }

    pub fn as_label(self) -> &'static str {
        match self {
            HeartbeatRecording::NewNode => "new",
            HeartbeatRecording::RefreshedExisting => "refreshed",
        }
    }
}

impl fmt::Debug for HeartbeatRecording {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HeartbeatRecording::{}", self.as_label())
    }
}

impl Clone for HeartbeatRecording {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for HeartbeatRecording {}

impl PartialEq for HeartbeatRecording {
    fn eq(&self, other: &Self) -> bool {
        self.as_label() == other.as_label()
    }
}

impl Eq for HeartbeatRecording {}

impl std::hash::Hash for HeartbeatRecording {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_label().hash(state);
    }
}

impl Default for HeartbeatRecording {
    fn default() -> Self {
        HeartbeatRecording::NewNode
    }
}
