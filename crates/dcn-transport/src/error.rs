//! Transport failures.

use std::fmt;
use std::io;

/// What can go wrong on the wire.
pub enum TransportError {
    /// A socket operation failed.
    Io { detail: String },
    /// The peer closed the connection mid-frame.
    UnexpectedEof { detail: String },
    /// A frame length was zero or above `MAX_MESSAGE_SIZE`.
    InvalidFrameLength { length: u32 },
    /// The protocol decoder rejected the payload.
    Protocol { detail: String },
    /// No connection is registered for that node.
    UnknownNode { node_id: String },
    /// The send buffer could not accept the frame.
    SendFailed { detail: String },
}

impl TransportError {
    pub fn message(&self) -> String {
        match self {
            TransportError::Io { detail } => detail.clone(),
            TransportError::UnexpectedEof { detail } => detail.clone(),
            TransportError::InvalidFrameLength { length } => {
                format!("frame length {} is out of range", length)
            }
            TransportError::Protocol { detail } => detail.clone(),
            TransportError::UnknownNode { node_id } => {
                format!("no connection registered for {}", node_id)
            }
            TransportError::SendFailed { detail } => detail.clone(),
        }
    }
}

impl fmt::Debug for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TransportError({:?})", self.message())
    }
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for TransportError {
    fn clone(&self) -> Self {
        match self {
            TransportError::Io { detail } => TransportError::Io {
                detail: detail.clone(),
            },
            TransportError::UnexpectedEof { detail } => TransportError::UnexpectedEof {
                detail: detail.clone(),
            },
            TransportError::InvalidFrameLength { length } => {
                TransportError::InvalidFrameLength { length: *length }
            }
            TransportError::Protocol { detail } => TransportError::Protocol {
                detail: detail.clone(),
            },
            TransportError::UnknownNode { node_id } => TransportError::UnknownNode {
                node_id: node_id.clone(),
            },
            TransportError::SendFailed { detail } => TransportError::SendFailed {
                detail: detail.clone(),
            },
        }
    }
}

impl PartialEq for TransportError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for TransportError {}

impl std::hash::Hash for TransportError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for TransportError {
    fn default() -> Self {
        TransportError::Io {
            detail: String::new(),
        }
    }
}

impl std::error::Error for TransportError {}

impl From<io::Error> for TransportError {
    fn from(error: io::Error) -> Self {
        TransportError::Io {
            detail: error.to_string(),
        }
    }
}

impl From<dcn_codec::binary::CodecError> for TransportError {
    fn from(error: dcn_codec::binary::CodecError) -> Self {
        TransportError::Protocol {
            detail: error.message(),
        }
    }
}

impl From<dcn_protocol::error::ProtocolError> for TransportError {
    fn from(error: dcn_protocol::error::ProtocolError) -> Self {
        TransportError::Protocol {
            detail: error.message(),
        }
    }
}
