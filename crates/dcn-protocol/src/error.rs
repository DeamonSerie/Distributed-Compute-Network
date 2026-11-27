//! Protocol failures.

use std::fmt;

use dcn_codec::binary::CodecError;

/// Everything that can go wrong while framing or decoding DCN messages.
pub enum ProtocolError {
    /// The message type byte is not one of the eight v1 types.
    UnknownMessageType { byte: u8 },
    /// A task result carried a status byte that is not a `TaskStatus`.
    UnknownTaskStatus { byte: u8 },
    /// The four-byte frame length was zero or above `MAX_MESSAGE_SIZE`.
    InvalidFrameLength { length: u32 },
    /// A field ended before its declared length, or declared more than allowed.
    Malformed { detail: String },
    /// The underlying primitive decoder failed.
    CodecFailure { error: CodecError },
    /// A node id, task id or sender id was empty or oversized.
    InvalidIdentifier { detail: String },
    /// An admin response could not be read back.
    InvalidAdminResponse { detail: String },
    /// The acknowledgement text was not of the form `ack:<node_id>`.
    InvalidAcknowledgement { text: String },
    /// A discovery state document did not have the expected shape.
    InvalidDiscoveryState { detail: String },
}

impl ProtocolError {
    pub fn message(&self) -> String {
        match self {
            ProtocolError::UnknownMessageType { byte } => {
                format!("unknown message type byte {}", byte)
            }
            ProtocolError::UnknownTaskStatus { byte } => {
                format!("unknown task status byte {}", byte)
            }
            ProtocolError::InvalidFrameLength { length } => {
                format!("frame length {} is out of range", length)
            }
            ProtocolError::Malformed { detail } => detail.clone(),
            ProtocolError::CodecFailure { error } => error.message(),
            ProtocolError::InvalidIdentifier { detail } => detail.clone(),
            ProtocolError::InvalidAdminResponse { detail } => detail.clone(),
            ProtocolError::InvalidAcknowledgement { text } => {
                format!("invalid acknowledgement payload {:?}", text)
            }
            ProtocolError::InvalidDiscoveryState { detail } => detail.clone(),
        }
    }
}

impl fmt::Debug for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ProtocolError({:?})", self.message())
    }
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for ProtocolError {
    fn clone(&self) -> Self {
        match self {
            ProtocolError::UnknownMessageType { byte } => {
                ProtocolError::UnknownMessageType { byte: *byte }
            }
            ProtocolError::UnknownTaskStatus { byte } => {
                ProtocolError::UnknownTaskStatus { byte: *byte }
            }
            ProtocolError::InvalidFrameLength { length } => ProtocolError::InvalidFrameLength {
                length: *length,
            },
            ProtocolError::Malformed { detail } => ProtocolError::Malformed {
                detail: detail.clone(),
            },
            ProtocolError::CodecFailure { error } => ProtocolError::CodecFailure {
                error: error.clone(),
            },
            ProtocolError::InvalidIdentifier { detail } => ProtocolError::InvalidIdentifier {
                detail: detail.clone(),
            },
            ProtocolError::InvalidAdminResponse { detail } => ProtocolError::InvalidAdminResponse {
                detail: detail.clone(),
            },
            ProtocolError::InvalidAcknowledgement { text } => {
                ProtocolError::InvalidAcknowledgement { text: text.clone() }
            }
            ProtocolError::InvalidDiscoveryState { detail } => {
                ProtocolError::InvalidDiscoveryState {
                    detail: detail.clone(),
                }
            }
        }
    }
}

impl PartialEq for ProtocolError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for ProtocolError {}

impl std::hash::Hash for ProtocolError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for ProtocolError {
    fn default() -> Self {
        ProtocolError::Malformed {
            detail: String::new(),
        }
    }
}

impl std::error::Error for ProtocolError {}

impl From<CodecError> for ProtocolError {
    fn from(error: CodecError) -> Self {
        ProtocolError::CodecFailure { error }
    }
}
