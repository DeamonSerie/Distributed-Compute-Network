//! Admin failures.

use std::fmt;

/// What can go wrong in the admin console.
pub enum AdminError {
    /// Connecting to the coordinator failed.
    ConnectionFailed { detail: String },
    /// Not connected.
    NotConnected,
    /// No connection handle.
    NoConnection,
    /// Response too large.
    ResponseTooLarge,
    /// IO error.
    Io { detail: String },
    /// Protocol error.
    Protocol { detail: String },
}

impl AdminError {
    pub fn message(&self) -> String {
        match self {
            AdminError::ConnectionFailed { detail } => detail.clone(),
            AdminError::NotConnected => String::from("not connected to coordinator"),
            AdminError::NoConnection => String::from("no connection handle"),
            AdminError::ResponseTooLarge => String::from("response too large"),
            AdminError::Io { detail } => detail.clone(),
            AdminError::Protocol { detail } => detail.clone(),
        }
    }
}

impl fmt::Debug for AdminError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AdminError({:?})", self.message())
    }
}

impl fmt::Display for AdminError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for AdminError {
    fn clone(&self) -> Self {
        match self {
            AdminError::ConnectionFailed { detail } => AdminError::ConnectionFailed {
                detail: detail.clone(),
            },
            AdminError::NotConnected => AdminError::NotConnected,
            AdminError::NoConnection => AdminError::NoConnection,
            AdminError::ResponseTooLarge => AdminError::ResponseTooLarge,
            AdminError::Io { detail } => AdminError::Io {
                detail: detail.clone(),
            },
            AdminError::Protocol { detail } => AdminError::Protocol {
                detail: detail.clone(),
            },
        }
    }
}

impl PartialEq for AdminError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for AdminError {}

impl std::hash::Hash for AdminError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for AdminError {
    fn default() -> Self {
        AdminError::NotConnected
    }
}

impl std::error::Error for AdminError {}

impl From<std::io::Error> for AdminError {
    fn from(error: std::io::Error) -> Self {
        AdminError::Io {
            detail: error.to_string(),
        }
    }
}

impl From<dcn_transport::TransportError> for AdminError {
    fn from(error: dcn_transport::TransportError) -> Self {
        AdminError::Io {
            detail: error.message(),
        }
    }
}

impl From<dcn_protocol::error::ProtocolError> for AdminError {
    fn from(error: dcn_protocol::error::ProtocolError) -> Self {
        AdminError::Protocol {
            detail: error.message(),
        }
    }
}
