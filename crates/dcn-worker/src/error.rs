//! Worker failures.

use std::fmt;

/// What can go wrong in the worker.
pub enum WorkerError {
    /// Connecting to the coordinator failed.
    ConnectionFailed { detail: String },
    /// Reading or writing a frame failed.
    Io { detail: String },
    /// A protocol error.
    Protocol { detail: String },
    /// Resource detection failed.
    ResourceDetection { detail: String },
}

impl WorkerError {
    pub fn message(&self) -> String {
        match self {
            WorkerError::ConnectionFailed { detail } => detail.clone(),
            WorkerError::Io { detail } => detail.clone(),
            WorkerError::Protocol { detail } => detail.clone(),
            WorkerError::ResourceDetection { detail } => detail.clone(),
        }
    }
}

impl fmt::Debug for WorkerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "WorkerError({:?})", self.message())
    }
}

impl fmt::Display for WorkerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for WorkerError {
    fn clone(&self) -> Self {
        match self {
            WorkerError::ConnectionFailed { detail } => WorkerError::ConnectionFailed {
                detail: detail.clone(),
            },
            WorkerError::Io { detail } => WorkerError::Io {
                detail: detail.clone(),
            },
            WorkerError::Protocol { detail } => WorkerError::Protocol {
                detail: detail.clone(),
            },
            WorkerError::ResourceDetection { detail } => WorkerError::ResourceDetection {
                detail: detail.clone(),
            },
        }
    }
}

impl PartialEq for WorkerError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for WorkerError {}

impl std::hash::Hash for WorkerError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for WorkerError {
    fn default() -> Self {
        WorkerError::Io {
            detail: String::new(),
        }
    }
}

impl std::error::Error for WorkerError {}

impl From<std::io::Error> for WorkerError {
    fn from(error: std::io::Error) -> Self {
        WorkerError::Io {
            detail: error.to_string(),
        }
    }
}

impl From<dcn_transport::TransportError> for WorkerError {
    fn from(error: dcn_transport::TransportError) -> Self {
        WorkerError::Io {
            detail: error.message(),
        }
    }
}

impl From<dcn_protocol::error::ProtocolError> for WorkerError {
    fn from(error: dcn_protocol::error::ProtocolError) -> Self {
        WorkerError::Protocol {
            detail: error.message(),
        }
    }
}
