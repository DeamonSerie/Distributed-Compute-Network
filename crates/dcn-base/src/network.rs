//! Network naming: the host a worker dials.

use std::fmt;

/// A coordinator host name or address, as it appears in configuration.
pub struct HostName {
    pub text: String,
}

impl HostName {
    pub fn new(text: String) -> HostName {
        HostName { text }
    }

    pub fn localhost() -> HostName {
        HostName {
            text: String::from("127.0.0.1"),
        }
    }

    /// The wildcard address the coordinator binds to, matching the Zig listener.
    pub fn any() -> HostName {
        HostName {
            text: String::from("0.0.0.0"),
        }
    }

    pub fn parse(text: &str) -> std::result::Result<HostName, HostNameParseError> {
        if text.is_empty() {
            return Err(HostNameParseError::Empty);
        }
        if text.len() > 253 {
            return Err(HostNameParseError::TooLong { found: text.len() });
        }
        Ok(HostName {
            text: text.to_string(),
        })
    }

    pub fn as_str(&self) -> &str {
        self.text.as_str()
    }

    pub fn is_wildcard(&self) -> bool {
        self.text == "0.0.0.0" || self.text == "::"
    }
}

impl fmt::Debug for HostName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HostName({:?})", self.text)
    }
}

impl fmt::Display for HostName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.text)
    }
}

impl Clone for HostName {
    fn clone(&self) -> Self {
        HostName {
            text: self.text.clone(),
        }
    }
}

impl PartialEq for HostName {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for HostName {}

impl std::hash::Hash for HostName {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.text.hash(state);
    }
}

impl Default for HostName {
    fn default() -> Self {
        HostName {
            text: String::from("127.0.0.1"),
        }
    }
}

/// Why a host name was rejected.
pub enum HostNameParseError {
    Empty,
    TooLong { found: usize },
}

impl HostNameParseError {
    pub fn message(&self) -> String {
        match self {
            HostNameParseError::Empty => String::from("host name must not be empty"),
            HostNameParseError::TooLong { found } => {
                format!("host name of {} characters is longer than 253", found)
            }
        }
    }
}

impl fmt::Debug for HostNameParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HostNameParseError::Empty => write!(f, "HostNameParseError::Empty"),
            HostNameParseError::TooLong { found } => {
                write!(f, "HostNameParseError::TooLong({})", found)
            }
        }
    }
}

impl Clone for HostNameParseError {
    fn clone(&self) -> Self {
        match self {
            HostNameParseError::Empty => HostNameParseError::Empty,
            HostNameParseError::TooLong { found } => {
                HostNameParseError::TooLong { found: *found }
            }
        }
    }
}

impl PartialEq for HostNameParseError {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (HostNameParseError::Empty, HostNameParseError::Empty) => true,
            (
                HostNameParseError::TooLong { found: left },
                HostNameParseError::TooLong { found: right },
            ) => left == right,
            _ => false,
        }
    }
}

impl Eq for HostNameParseError {}

impl std::hash::Hash for HostNameParseError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            HostNameParseError::Empty => 0u8.hash(state),
            HostNameParseError::TooLong { found } => {
                1u8.hash(state);
                found.hash(state);
            }
        }
    }
}

impl Default for HostNameParseError {
    fn default() -> Self {
        HostNameParseError::Empty
    }
}

impl fmt::Display for HostNameParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl std::error::Error for HostNameParseError {}

#[cfg(test)]
mod tests {
    use super::HostName;
    use super::HostNameParseError;

    #[test]
    fn host_names_validate() {
        assert_eq!(HostName::parse("").unwrap_err(), HostNameParseError::Empty);
        assert_eq!(HostName::parse("192.168.1.100").unwrap().as_str(), "192.168.1.100");
        assert_eq!(HostName::default(), HostName::localhost());
        assert!(HostName::any().is_wildcard());
    }
}
