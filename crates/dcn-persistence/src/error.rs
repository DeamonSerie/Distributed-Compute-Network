//! Persistence failures.

use std::fmt;

use dcn_codec::json::JsonParseError;
use dcn_runtime::fs::FileSystemError;

/// What can go wrong reading or writing persisted state.
pub enum PersistenceError {
    /// The JSON document could not be parsed.
    InvalidJson { error: JsonParseError },
    /// A required field was missing.
    MissingField { field: String },
    /// A field had the wrong JSON type.
    WrongFieldType { field: String, expected: String },
    /// A field value was out of range.
    OutOfRange { field: String, detail: String },
    /// The file system operation failed.
    FileSystem { error: FileSystemError },
    /// The persistence directory could not be created.
    DirectoryCreation { detail: String },
}

impl PersistenceError {
    pub fn message(&self) -> String {
        match self {
            PersistenceError::InvalidJson { error } => {
                format!("persisted JSON is invalid: {}", error.message())
            }
            PersistenceError::MissingField { field } => {
                format!("persisted document is missing field {:?}", field)
            }
            PersistenceError::WrongFieldType { field, expected } => {
                format!("persisted field {:?} must be {}", field, expected)
            }
            PersistenceError::OutOfRange { field, detail } => {
                format!("persisted field {:?} is out of range: {}", field, detail)
            }
            PersistenceError::FileSystem { error } => error.message(),
            PersistenceError::DirectoryCreation { detail } => detail.clone(),
        }
    }
}

impl fmt::Debug for PersistenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PersistenceError({:?})", self.message())
    }
}

impl fmt::Display for PersistenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for PersistenceError {
    fn clone(&self) -> Self {
        match self {
            PersistenceError::InvalidJson { error } => PersistenceError::InvalidJson {
                error: error.clone(),
            },
            PersistenceError::MissingField { field } => PersistenceError::MissingField {
                field: field.clone(),
            },
            PersistenceError::WrongFieldType { field, expected } => {
                PersistenceError::WrongFieldType {
                    field: field.clone(),
                    expected: expected.clone(),
                }
            }
            PersistenceError::OutOfRange { field, detail } => PersistenceError::OutOfRange {
                field: field.clone(),
                detail: detail.clone(),
            },
            PersistenceError::FileSystem { error } => PersistenceError::FileSystem {
                error: error.clone(),
            },
            PersistenceError::DirectoryCreation { detail } => {
                PersistenceError::DirectoryCreation {
                    detail: detail.clone(),
                }
            }
        }
    }
}

impl PartialEq for PersistenceError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for PersistenceError {}

impl std::hash::Hash for PersistenceError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for PersistenceError {
    fn default() -> Self {
        PersistenceError::MissingField {
            field: String::new(),
        }
    }
}

impl std::error::Error for PersistenceError {}

impl From<FileSystemError> for PersistenceError {
    fn from(error: FileSystemError) -> Self {
        PersistenceError::FileSystem { error }
    }
}

impl From<JsonParseError> for PersistenceError {
    fn from(error: JsonParseError) -> Self {
        PersistenceError::InvalidJson { error }
    }
}
