//! Big-endian binary writer and reader.
//!
//! Every multi-byte integer and every `f64` on the DCN wire is big-endian, as
//! `std.io.Writer.writeIntBig` produced. Floats travel as their IEEE-754 bit
//! pattern, which is what `@bitCast` wrote in Zig.

use std::fmt;

/// Collects bytes for one encoded payload.
pub struct BigEndianWriter {
    pub buffer: Vec<u8>,
}

impl BigEndianWriter {
    pub fn new() -> BigEndianWriter {
        BigEndianWriter { buffer: Vec::new() }
    }

    pub fn with_capacity(capacity: usize) -> BigEndianWriter {
        BigEndianWriter {
            buffer: Vec::with_capacity(capacity),
        }
    }

    pub fn write_u8(&mut self, value: u8) -> &mut BigEndianWriter {
        self.buffer.push(value);
        self
    }

    pub fn write_u16(&mut self, value: u16) -> &mut BigEndianWriter {
        self.buffer.extend_from_slice(&value.to_be_bytes());
        self
    }

    pub fn write_u32(&mut self, value: u32) -> &mut BigEndianWriter {
        self.buffer.extend_from_slice(&value.to_be_bytes());
        self
    }

    pub fn write_u64(&mut self, value: u64) -> &mut BigEndianWriter {
        self.buffer.extend_from_slice(&value.to_be_bytes());
        self
    }

    pub fn write_i64(&mut self, value: i64) -> &mut BigEndianWriter {
        self.buffer.extend_from_slice(&value.to_be_bytes());
        self
    }

    /// Writes the IEEE-754 bit pattern of `value`, the way `@bitCast(f64)` did.
    pub fn write_f64(&mut self, value: f64) -> &mut BigEndianWriter {
        self.write_u64(value.to_bits())
    }

    pub fn write_raw_bytes(&mut self, bytes: &[u8]) -> &mut BigEndianWriter {
        self.buffer.extend_from_slice(bytes);
        self
    }

    /// Writes a `u32` big-endian length followed by the bytes, the encoding the
    /// Zig serializers used for every variable-length field.
    pub fn write_length_prefixed_bytes(&mut self, bytes: &[u8]) -> &mut BigEndianWriter {
        self.write_u32(bytes.len() as u32);
        self.write_raw_bytes(bytes)
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    pub fn as_slice(&self) -> &[u8] {
        self.buffer.as_slice()
    }

    pub fn into_buffer(self) -> Vec<u8> {
        self.buffer
    }
}

impl fmt::Debug for BigEndianWriter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BigEndianWriter")
            .field("len", &self.buffer.len())
            .finish()
    }
}

impl Clone for BigEndianWriter {
    fn clone(&self) -> Self {
        BigEndianWriter {
            buffer: self.buffer.clone(),
        }
    }
}

impl PartialEq for BigEndianWriter {
    fn eq(&self, other: &Self) -> bool {
        self.buffer == other.buffer
    }
}

impl Eq for BigEndianWriter {}

impl std::hash::Hash for BigEndianWriter {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.buffer.hash(state);
    }
}

impl Default for BigEndianWriter {
    fn default() -> Self {
        BigEndianWriter::new()
    }
}

/// Walks a payload, decoding big-endian primitives.
pub struct BigEndianReader<'a> {
    pub data: &'a [u8],
    pub position: usize,
}

impl<'a> BigEndianReader<'a> {
    pub fn new(data: &'a [u8]) -> BigEndianReader<'a> {
        BigEndianReader { data, position: 0 }
    }

    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.position)
    }

    pub fn has_remaining(&self) -> bool {
        self.remaining() > 0
    }

    pub fn read_u8(&mut self) -> std::result::Result<u8, CodecError> {
        let slice = self.take(1)?;
        Ok(slice[0])
    }

    pub fn read_u16(&mut self) -> std::result::Result<u16, CodecError> {
        let slice = self.take(2)?;
        let mut bytes = [0u8; 2];
        bytes.copy_from_slice(slice);
        Ok(u16::from_be_bytes(bytes))
    }

    pub fn read_u32(&mut self) -> std::result::Result<u32, CodecError> {
        let slice = self.take(4)?;
        let mut bytes = [0u8; 4];
        bytes.copy_from_slice(slice);
        Ok(u32::from_be_bytes(bytes))
    }

    pub fn read_u64(&mut self) -> std::result::Result<u64, CodecError> {
        let slice = self.take(8)?;
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(slice);
        Ok(u64::from_be_bytes(bytes))
    }

    pub fn read_i64(&mut self) -> std::result::Result<i64, CodecError> {
        let slice = self.take(8)?;
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(slice);
        Ok(i64::from_be_bytes(bytes))
    }

    /// Reads an IEEE-754 bit pattern back into an `f64`, the inverse of
    /// `write_f64`.
    pub fn read_f64(&mut self) -> std::result::Result<f64, CodecError> {
        let bits = self.read_u64()?;
        Ok(f64::from_bits(bits))
    }

    pub fn take(&mut self, count: usize) -> std::result::Result<&'a [u8], CodecError> {
        if count > self.remaining() {
            return Err(CodecError::UnexpectedEnd {
                needed: count,
                remaining: self.remaining(),
            });
        }
        let start = self.position;
        self.position += count;
        Ok(&self.data[start..start + count])
    }

    /// Reads a `u32` length followed by that many bytes, refusing lengths above
    /// `limit` exactly as the Zig decoders refused oversized fields.
    pub fn read_length_prefixed_bytes(
        &mut self,
        limit: usize,
    ) -> std::result::Result<&'a [u8], CodecError> {
        let declared = self.read_u32()? as usize;
        if declared > limit {
            return Err(CodecError::LengthExceedsLimit { declared, limit });
        }
        self.take(declared)
    }
}

impl<'a> fmt::Debug for BigEndianReader<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BigEndianReader")
            .field("len", &self.data.len())
            .field("position", &self.position)
            .finish()
    }
}

impl<'a> Clone for BigEndianReader<'a> {
    fn clone(&self) -> Self {
        BigEndianReader {
            data: self.data,
            position: self.position,
        }
    }
}

impl<'a> Copy for BigEndianReader<'a> {}

impl<'a> PartialEq for BigEndianReader<'a> {
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data && self.position == other.position
    }
}

impl<'a> Eq for BigEndianReader<'a> {}

impl<'a> std::hash::Hash for BigEndianReader<'a> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.data.hash(state);
        self.position.hash(state);
    }
}

impl<'a> Default for BigEndianReader<'a> {
    fn default() -> Self {
        BigEndianReader {
            data: &[],
            position: 0,
        }
    }
}

/// Why a payload could not be decoded.
pub enum CodecError {
    UnexpectedEnd { needed: usize, remaining: usize },
    LengthExceedsLimit { declared: usize, limit: usize },
    ValueOutOfRange { field: String, value: i64 },
}

impl CodecError {
    pub fn message(&self) -> String {
        match self {
            CodecError::UnexpectedEnd { needed, remaining } => format!(
                "payload ended early: needed {} more bytes, {} remain",
                needed, remaining
            ),
            CodecError::LengthExceedsLimit { declared, limit } => format!(
                "declared length of {} bytes exceeds the {} byte limit",
                declared, limit
            ),
            CodecError::ValueOutOfRange { field, value } => {
                format!("field {} has out-of-range value {}", field, value)
            }
        }
    }
}

impl fmt::Debug for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CodecError({:?})", self.message())
    }
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for CodecError {
    fn clone(&self) -> Self {
        match self {
            CodecError::UnexpectedEnd { needed, remaining } => CodecError::UnexpectedEnd {
                needed: *needed,
                remaining: *remaining,
            },
            CodecError::LengthExceedsLimit { declared, limit } => {
                CodecError::LengthExceedsLimit {
                    declared: *declared,
                    limit: *limit,
                }
            }
            CodecError::ValueOutOfRange { field, value } => CodecError::ValueOutOfRange {
                field: field.clone(),
                value: *value,
            },
        }
    }
}

impl PartialEq for CodecError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for CodecError {}

impl std::hash::Hash for CodecError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for CodecError {
    fn default() -> Self {
        CodecError::UnexpectedEnd {
            needed: 0,
            remaining: 0,
        }
    }
}

impl std::error::Error for CodecError {}

/// The four-byte big-endian length in front of every frame.
pub struct LengthPrefix {
    pub value: u32,
}

impl LengthPrefix {
    pub fn new(value: u32) -> LengthPrefix {
        LengthPrefix { value }
    }

    pub fn from_length(length: usize) -> LengthPrefix {
        LengthPrefix {
            value: length as u32,
        }
    }

    pub fn encode(self) -> [u8; 4] {
        self.value.to_be_bytes()
    }

    pub fn decode(bytes: &[u8]) -> std::result::Result<LengthPrefix, CodecError> {
        if bytes.len() < 4 {
            return Err(CodecError::UnexpectedEnd {
                needed: 4,
                remaining: bytes.len(),
            });
        }
        let mut buffer = [0u8; 4];
        buffer.copy_from_slice(&bytes[0..4]);
        Ok(LengthPrefix {
            value: u32::from_be_bytes(buffer),
        })
    }

    pub fn as_usize(self) -> usize {
        self.value as usize
    }
}

impl fmt::Debug for LengthPrefix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "LengthPrefix({})", self.value)
    }
}

impl fmt::Display for LengthPrefix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Clone for LengthPrefix {
    fn clone(&self) -> Self {
        LengthPrefix { value: self.value }
    }
}

impl Copy for LengthPrefix {}

impl PartialEq for LengthPrefix {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for LengthPrefix {}

impl PartialOrd for LengthPrefix {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for LengthPrefix {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.value.cmp(&other.value)
    }
}

impl std::hash::Hash for LengthPrefix {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for LengthPrefix {
    fn default() -> Self {
        LengthPrefix { value: 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::BigEndianReader;
    use super::BigEndianWriter;
    use super::CodecError;
    use super::LengthPrefix;

    #[test]
    fn primitives_are_big_endian() {
        let mut writer = BigEndianWriter::new();
        writer.write_u8(0xAB).write_u32(0x0102_0304).write_u64(1);
        assert_eq!(
            writer.as_slice(),
            &[0xAB, 0x01, 0x02, 0x03, 0x04, 0, 0, 0, 0, 0, 0, 0, 1]
        );
    }

    #[test]
    fn floats_round_trip_through_their_bit_pattern() {
        let mut writer = BigEndianWriter::new();
        writer.write_f64(32.0).write_f64(0.8).write_f64(45.5);
        let mut reader = BigEndianReader::new(writer.as_slice());
        assert_eq!(reader.read_f64().unwrap(), 32.0);
        assert_eq!(reader.read_f64().unwrap(), 0.8);
        assert_eq!(reader.read_f64().unwrap(), 45.5);
        assert!(!reader.has_remaining());
    }

    #[test]
    fn length_prefixed_fields_round_trip() {
        let mut writer = BigEndianWriter::new();
        writer.write_length_prefixed_bytes(b"worker-001");
        let mut reader = BigEndianReader::new(writer.as_slice());
        assert_eq!(reader.read_length_prefixed_bytes(256).unwrap(), b"worker-001");
    }

    #[test]
    fn oversized_lengths_are_refused() {
        let mut writer = BigEndianWriter::new();
        writer.write_u32(4096);
        let mut reader = BigEndianReader::new(writer.as_slice());
        let outcome = reader.read_length_prefixed_bytes(256);
        assert_eq!(
            outcome.unwrap_err(),
            CodecError::LengthExceedsLimit {
                declared: 4096,
                limit: 256
            }
        );
    }

    #[test]
    fn truncated_payloads_report_how_much_was_needed() {
        let mut reader = BigEndianReader::new(&[1, 2]);
        let outcome = reader.read_u32();
        assert_eq!(
            outcome.unwrap_err(),
            CodecError::UnexpectedEnd {
                needed: 4,
                remaining: 2
            }
        );
    }

    #[test]
    fn length_prefixes_round_trip() {
        let prefix = LengthPrefix::from_length(1234);
        assert_eq!(prefix.encode(), [0, 0, 0x04, 0xD2]);
        assert_eq!(LengthPrefix::decode(&prefix.encode()).unwrap(), prefix);
        assert!(LengthPrefix::decode(&[0, 0]).is_err());
    }
}
