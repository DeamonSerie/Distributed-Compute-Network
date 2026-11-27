//! Configuration failures.

use std::fmt;

use dcn_base::roles::RoleParseError;
use dcn_codec::json::JsonParseError;
use dcn_runtime::fs::FileSystemError;

/// Everything that can go wrong while loading configuration.
pub enum ConfigError {
    /// The JSON document could not be parsed.
    InvalidJson { error: JsonParseError },
    /// A field had the wrong JSON type.
    WrongFieldType { field: String, expected: String },
    /// A required value was out of range, e.g. a port above 65535.
    OutOfRange { field: String, detail: String },
    /// The role name was not `coordinator`, `worker` or `admin`.
    UnknownRole { error: RoleParseError },
    /// No role argument was supplied.
    MissingRole,
    /// The config file could not be read.
    FileSystem { error: FileSystemError },
    /// An unrecognised command-line flag.
    UnknownFlag { flag: String },
}

impl ConfigError {
    pub fn message(&self) -> String {
        match self {
            ConfigError::InvalidJson { error } => {
                format!("configuration is not valid JSON: {}", error.message())
            }
            ConfigError::WrongFieldType { field, expected } => {
                format!("configuration field {:?} must be {}", field, expected)
            }
            ConfigError::OutOfRange { field, detail } => {
                format!("configuration field {:?} is out of range: {}", field, detail)
            }
            ConfigError::UnknownRole { error } => error.message(),
            ConfigError::MissingRole => String::from(
                "no role given; expected one of `coordinator`, `worker`, `admin`",
            ),
            ConfigError::FileSystem { error } => error.message(),
            ConfigError::UnknownFlag { flag } => format!("unknown flag {:?}", flag),
        }
    }
}

impl fmt::Debug for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConfigError({:?})", self.message())
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for ConfigError {
    fn clone(&self) -> Self {
        match self {
            ConfigError::InvalidJson { error } => ConfigError::InvalidJson {
                error: error.clone(),
            },
            ConfigError::WrongFieldType { field, expected } => ConfigError::WrongFieldType {
                field: field.clone(),
                expected: expected.clone(),
            },
            ConfigError::OutOfRange { field, detail } => ConfigError::OutOfRange {
                field: field.clone(),
                detail: detail.clone(),
            },
            ConfigError::UnknownRole { error } => ConfigError::UnknownRole {
                error: error.clone(),
            },
            ConfigError::MissingRole => ConfigError::MissingRole,
            ConfigError::FileSystem { error } => ConfigError::FileSystem {
                error: error.clone(),
            },
            ConfigError::UnknownFlag { flag } => ConfigError::UnknownFlag {
                flag: flag.clone(),
            },
        }
    }
}

impl PartialEq for ConfigError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for ConfigError {}

impl std::hash::Hash for ConfigError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for ConfigError {
    fn default() -> Self {
        ConfigError::MissingRole
    }
}

impl std::error::Error for ConfigError {}

impl From<JsonParseError> for ConfigError {
    fn from(error: JsonParseError) -> Self {
        ConfigError::InvalidJson { error }
    }
}

impl From<FileSystemError> for ConfigError {
    fn from(error: FileSystemError) -> Self {
        ConfigError::FileSystem { error }
    }
}

impl From<RoleParseError> for ConfigError {
    fn from(error: RoleParseError) -> Self {
        ConfigError::UnknownRole { error }
    }
}
