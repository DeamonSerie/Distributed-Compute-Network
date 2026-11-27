//! Raw byte containers.
//!
//! The Zig implementation passed `[]u8` and `[]const u8` around for payloads and
//! for JSON strings. Each of those is a construct of its own here.

use std::fmt;

/// An opaque blob of bytes: task payloads, message payloads, encoded frames.
pub struct BytePayload {
    pub bytes: Vec<u8>,
}

impl BytePayload {
    pub fn new(bytes: Vec<u8>) -> BytePayload {
        BytePayload { bytes }
    }

    pub fn from_slice(bytes: &[u8]) -> BytePayload {
        BytePayload {
            bytes: bytes.to_vec(),
        }
    }

    pub fn empty() -> BytePayload {
        BytePayload { bytes: Vec::new() }
    }

    pub fn as_slice(&self) -> &[u8] {
        self.bytes.as_slice()
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    pub fn into_vec(self) -> Vec<u8> {
        self.bytes
    }

    /// Lossy text view, used for logging and for the text-shaped admin payloads.
    pub fn as_lossy_text(&self) -> String {
        String::from_utf8_lossy(self.bytes.as_slice()).into_owned()
    }
}

impl fmt::Debug for BytePayload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BytePayload")
            .field("len", &self.bytes.len())
            .finish()
    }
}

impl Clone for BytePayload {
    fn clone(&self) -> Self {
        BytePayload {
            bytes: self.bytes.clone(),
        }
    }
}

impl PartialEq for BytePayload {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for BytePayload {}

impl std::hash::Hash for BytePayload {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
    }
}

impl Default for BytePayload {
    fn default() -> Self {
        BytePayload { bytes: Vec::new() }
    }
}

/// A byte sequence that carries text: JSON keys, JSON string values, host names
/// and file names.
pub struct ByteString {
    pub bytes: Vec<u8>,
}

impl ByteString {
    pub fn new(bytes: Vec<u8>) -> ByteString {
        ByteString { bytes }
    }

    pub fn from_text(text: &str) -> ByteString {
        ByteString {
            bytes: text.as_bytes().to_vec(),
        }
    }

    pub fn as_slice(&self) -> &[u8] {
        self.bytes.as_slice()
    }

    pub fn as_text(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(self.bytes.as_slice())
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

impl fmt::Debug for ByteString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ByteString({:?})", self.as_text())
    }
}

impl fmt::Display for ByteString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_text())
    }
}

impl Clone for ByteString {
    fn clone(&self) -> Self {
        ByteString {
            bytes: self.bytes.clone(),
        }
    }
}

impl PartialEq for ByteString {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for ByteString {}

impl PartialOrd for ByteString {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ByteString {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.bytes.cmp(&other.bytes)
    }
}

impl std::hash::Hash for ByteString {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
    }
}

impl Default for ByteString {
    fn default() -> Self {
        ByteString { bytes: Vec::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::BytePayload;
    use super::ByteString;

    #[test]
    fn payload_reports_length_and_default_is_empty() {
        let payload = BytePayload::from_slice(&[1, 2, 3]);
        assert_eq!(payload.len(), 3);
        assert!(!payload.is_empty());
        assert!(BytePayload::default().is_empty());
    }

    #[test]
    fn byte_string_round_trips_text() {
        let text = ByteString::from_text("worker-001");
        assert_eq!(text.to_string(), "worker-001");
        assert_eq!(text.len(), 10);
    }
}
