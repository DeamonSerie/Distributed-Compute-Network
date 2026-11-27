//! Coordinator failures.

use std::fmt;

/// What can go wrong in the coordinator.
pub enum CoordinatorError {
    /// Binding the listener failed.
    BindFailed { detail: String },
    /// A connection could not be accepted.
    AcceptFailed { detail: String },
    /// An IO error on a connection.
    Io { detail: String },
    /// A protocol error.
    Protocol { detail: String },
    /// Persistence failed.
    Persistence { detail: String },
    /// Configuration error.
    Config { detail: String },
}

impl CoordinatorError {
    pub fn message(&self) -> String {
        match self {
            CoordinatorError::BindFailed { detail } => detail.clone(),
            CoordinatorError::AcceptFailed { detail } => detail.clone(),
            CoordinatorError::Io { detail } => detail.clone(),
            CoordinatorError::Protocol { detail } => detail.clone(),
            CoordinatorError::Persistence { detail } => detail.clone(),
            CoordinatorError::Config { detail } => detail.clone(),
        }
    }
}

impl fmt::Debug for CoordinatorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CoordinatorError({:?})", self.message())
    }
}

impl fmt::Display for CoordinatorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for CoordinatorError {
    fn clone(&self) -> Self {
        match self {
            CoordinatorError::BindFailed { detail } => CoordinatorError::BindFailed {
                detail: detail.clone(),
            },
            CoordinatorError::AcceptFailed { detail } => CoordinatorError::AcceptFailed {
                detail: detail.clone(),
            },
            CoordinatorError::Io { detail } => CoordinatorError::Io {
                detail: detail.clone(),
            },
            CoordinatorError::Protocol { detail } => CoordinatorError::Protocol {
                detail: detail.clone(),
            },
            CoordinatorError::Persistence { detail } => CoordinatorError::Persistence {
                detail: detail.clone(),
            },
            CoordinatorError::Config { detail } => CoordinatorError::Config {
                detail: detail.clone(),
            },
        }
    }
}

impl PartialEq for CoordinatorError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for CoordinatorError {}

impl std::hash::Hash for CoordinatorError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for CoordinatorError {
    fn default() -> Self {
        CoordinatorError::Io {
            detail: String::new(),
        }
    }
}

impl std::error::Error for CoordinatorError {}

impl From<std::io::Error> for CoordinatorError {
    fn from(error: std::io::Error) -> Self {
        CoordinatorError::Io {
            detail: error.to_string(),
        }
    }
}

impl From<dcn_transport::TransportError> for CoordinatorError {
    fn from(error: dcn_transport::TransportError) -> Self {
        CoordinatorError::Io {
            detail: error.message(),
        }
    }
}

impl From<dcn_protocol::error::ProtocolError> for CoordinatorError {
    fn from(error: dcn_protocol::error::ProtocolError) -> Self {
        CoordinatorError::Protocol {
            detail: error.message(),
        }
    }
}

impl From<dcn_persistence::PersistenceError> for CoordinatorError {
    fn from(error: dcn_persistence::PersistenceError) -> Self {
        CoordinatorError::Persistence {
            detail: error.message(),
        }
    }
}
