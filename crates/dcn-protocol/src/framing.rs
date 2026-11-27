//! The four-byte length prefix in front of every message.
//!
//! `network.zig` wrote the encoded message length as a big-endian `u32` and
//! then the message. `FrameEncoder` builds those bytes; `FrameDecoder` accepts
//! arbitrary chunks and hands back one complete frame at a time, which is what
//! a TCP reader needs once a message spans two reads.

use std::fmt;

use dcn_base::bytes::BytePayload;
use dcn_base::constants::FRAME_LENGTH_PREFIX_SIZE;
use dcn_base::constants::MAX_MESSAGE_SIZE;
use dcn_codec::binary::LengthPrefix;

use crate::error::ProtocolError;

/// Wraps payloads in their length prefix.
pub struct FrameEncoder;

impl FrameEncoder {
    pub fn encode(payload: &BytePayload) -> BytePayload {
        FrameEncoder::encode_bytes(payload.as_slice())
    }

    pub fn encode_bytes(bytes: &[u8]) -> BytePayload {
        let mut framed = Vec::with_capacity(bytes.len() + FRAME_LENGTH_PREFIX_SIZE);
        framed.extend_from_slice(&LengthPrefix::from_length(bytes.len()).encode());
        framed.extend_from_slice(bytes);
        BytePayload::new(framed)
    }

    pub fn length_prefix_for(payload: &BytePayload) -> LengthPrefix {
        LengthPrefix::from_length(payload.len())
    }
}

impl fmt::Debug for FrameEncoder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FrameEncoder")
    }
}

impl Clone for FrameEncoder {
    fn clone(&self) -> Self {
        FrameEncoder
    }
}

impl Copy for FrameEncoder {}

impl PartialEq for FrameEncoder {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for FrameEncoder {}

impl std::hash::Hash for FrameEncoder {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        0u8.hash(state);
    }
}

impl Default for FrameEncoder {
    fn default() -> Self {
        FrameEncoder
    }
}

/// The result of asking a decoder for the next frame.
pub enum FrameDecodeOutcome {
    Frame(BytePayload),
    NeedMoreData,
}

impl FrameDecodeOutcome {
    pub fn frame(self) -> Option<BytePayload> {
        match self {
            FrameDecodeOutcome::Frame(payload) => Some(payload),
            FrameDecodeOutcome::NeedMoreData => None,
        }
    }

    pub fn is_frame(&self) -> bool {
        matches!(self, FrameDecodeOutcome::Frame(_))
    }
}

impl fmt::Debug for FrameDecodeOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameDecodeOutcome::Frame(payload) => write!(f, "FrameDecodeOutcome::Frame({:?})", payload),
            FrameDecodeOutcome::NeedMoreData => write!(f, "FrameDecodeOutcome::NeedMoreData"),
        }
    }
}

impl Clone for FrameDecodeOutcome {
    fn clone(&self) -> Self {
        match self {
            FrameDecodeOutcome::Frame(payload) => FrameDecodeOutcome::Frame(payload.clone()),
            FrameDecodeOutcome::NeedMoreData => FrameDecodeOutcome::NeedMoreData,
        }
    }
}

impl PartialEq for FrameDecodeOutcome {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (FrameDecodeOutcome::Frame(left), FrameDecodeOutcome::Frame(right)) => left == right,
            (FrameDecodeOutcome::NeedMoreData, FrameDecodeOutcome::NeedMoreData) => true,
            _ => false,
        }
    }
}

impl Eq for FrameDecodeOutcome {}

impl std::hash::Hash for FrameDecodeOutcome {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            FrameDecodeOutcome::Frame(payload) => {
                0u8.hash(state);
                payload.hash(state);
            }
            FrameDecodeOutcome::NeedMoreData => 1u8.hash(state),
        }
    }
}

impl Default for FrameDecodeOutcome {
    fn default() -> Self {
        FrameDecodeOutcome::NeedMoreData
    }
}

/// Reassembles frames from a byte stream.
pub struct FrameDecoder {
    pub buffer: Vec<u8>,
}

impl FrameDecoder {
    pub fn new() -> FrameDecoder {
        FrameDecoder { buffer: Vec::new() }
    }

    /// Appends freshly read bytes.
    pub fn push_bytes(&mut self, bytes: &[u8]) {
        self.buffer.extend_from_slice(bytes);
    }

    pub fn buffered_len(&self) -> usize {
        self.buffer.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    /// Returns the next complete frame, or `NeedMoreData` when the buffer does
    /// not hold one yet. A zero or oversized length prefix is a protocol error:
    /// the Zig reader logged it and skipped the message.
    pub fn next_frame(&mut self) -> std::result::Result<FrameDecodeOutcome, ProtocolError> {
        if self.buffer.len() < FRAME_LENGTH_PREFIX_SIZE {
            return Ok(FrameDecodeOutcome::NeedMoreData);
        }
        let prefix = LengthPrefix::decode(self.buffer.as_slice())?;
        let declared = prefix.as_usize();
        if declared == 0 || declared > MAX_MESSAGE_SIZE {
            return Err(ProtocolError::InvalidFrameLength {
                length: prefix.value,
            });
        }
        let total = FRAME_LENGTH_PREFIX_SIZE + declared;
        if self.buffer.len() < total {
            return Ok(FrameDecodeOutcome::NeedMoreData);
        }
        let body: Vec<u8> = self.buffer[FRAME_LENGTH_PREFIX_SIZE..total].to_vec();
        self.buffer.drain(..total);
        Ok(FrameDecodeOutcome::Frame(BytePayload::new(body)))
    }
}

impl fmt::Debug for FrameDecoder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FrameDecoder")
            .field("buffered", &self.buffer.len())
            .finish()
    }
}

impl Clone for FrameDecoder {
    fn clone(&self) -> Self {
        FrameDecoder {
            buffer: self.buffer.clone(),
        }
    }
}

impl PartialEq for FrameDecoder {
    fn eq(&self, other: &Self) -> bool {
        self.buffer == other.buffer
    }
}

impl Eq for FrameDecoder {}

impl std::hash::Hash for FrameDecoder {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.buffer.hash(state);
    }
}

impl Default for FrameDecoder {
    fn default() -> Self {
        FrameDecoder::new()
    }
}

#[cfg(test)]
mod tests {
    use super::FrameDecodeOutcome;
    use super::FrameDecoder;
    use super::FrameEncoder;
    use super::ProtocolError;
    use crate::messages::MessageEnvelope;
    use crate::serialization::MessageCodec;
    use dcn_base::bytes::BytePayload;
    use dcn_base::ids::SenderId;
    use dcn_base::measures::TimestampMillis;
    use dcn_base::message_type::MessageType;

    #[test]
    fn frame_encoding_matches_the_golden_bytes() {
        let framed = FrameEncoder::encode(&BytePayload::from_slice(b"hi"));
        assert_eq!(framed.as_slice(), &[0x00, 0x00, 0x00, 0x02, 0x68, 0x69]);
    }

    #[test]
    fn a_frame_split_across_reads_is_reassembled() {
        let framed = FrameEncoder::encode(&BytePayload::from_slice(b"hello world"));
        let mut decoder = FrameDecoder::new();

        decoder.push_bytes(&framed.as_slice()[..3]);
        assert_eq!(decoder.next_frame().unwrap(), FrameDecodeOutcome::NeedMoreData);

        decoder.push_bytes(&framed.as_slice()[3..7]);
        assert_eq!(decoder.next_frame().unwrap(), FrameDecodeOutcome::NeedMoreData);

        decoder.push_bytes(&framed.as_slice()[7..]);
        assert_eq!(
            decoder.next_frame().unwrap(),
            FrameDecodeOutcome::Frame(BytePayload::from_slice(b"hello world"))
        );
        assert!(decoder.is_empty());
    }

    #[test]
    fn two_frames_in_one_read_come_back_in_order() {
        let first = FrameEncoder::encode(&BytePayload::from_slice(b"one"));
        let second = FrameEncoder::encode(&BytePayload::from_slice(b"two"));
        let mut decoder = FrameDecoder::new();
        decoder.push_bytes(first.as_slice());
        decoder.push_bytes(second.as_slice());
        assert_eq!(
            decoder.next_frame().unwrap(),
            FrameDecodeOutcome::Frame(BytePayload::from_slice(b"one"))
        );
        assert_eq!(
            decoder.next_frame().unwrap(),
            FrameDecodeOutcome::Frame(BytePayload::from_slice(b"two"))
        );
        assert_eq!(decoder.next_frame().unwrap(), FrameDecodeOutcome::NeedMoreData);
    }

    #[test]
    fn a_real_envelope_survives_a_round_trip_through_the_framing_layer() {
        let envelope = MessageEnvelope::new(
            MessageType::AdminCommand,
            SenderId::from_text("admin-cli"),
            TimestampMillis::new(99),
            BytePayload::from_slice(b"list-nodes"),
        );
        let encoded = MessageCodec::encode_envelope(&envelope);
        let framed = FrameEncoder::encode(&encoded);

        let mut decoder = FrameDecoder::new();
        decoder.push_bytes(framed.as_slice());
        let decoded_frame = decoder.next_frame().unwrap().frame().unwrap();
        assert_eq!(MessageCodec::decode_envelope(&decoded_frame).unwrap(), envelope);
    }

    #[test]
    fn invalid_frame_lengths_are_rejected() {
        let mut decoder = FrameDecoder::new();
        decoder.push_bytes(&[0x00, 0x00, 0x00, 0x00]);
        assert_eq!(
            decoder.next_frame().unwrap_err(),
            ProtocolError::InvalidFrameLength { length: 0 }
        );

        let mut oversized = FrameDecoder::new();
        oversized.push_bytes(&[0x00, 0x20, 0x00, 0x00]);
        assert!(matches!(
            oversized.next_frame().unwrap_err(),
            ProtocolError::InvalidFrameLength { .. }
        ));
    }
}
