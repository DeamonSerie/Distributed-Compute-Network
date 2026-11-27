//! TCP frame reading and writing.

use std::fmt;
use std::io::Read;
use std::io::Write;
use std::net::TcpStream;

use dcn_base::bytes::BytePayload;
use dcn_base::constants::FRAME_LENGTH_PREFIX_SIZE;
use dcn_base::constants::MAX_MESSAGE_SIZE;
use dcn_codec::binary::LengthPrefix;
use dcn_protocol::framing::FrameEncoder;
use dcn_protocol::serialization::MessageCodec;

use crate::error::TransportError;

/// Reads framed payloads from a TCP stream.
pub struct TcpFrameReader {
    pub stream: std::net::TcpStream,
}

impl TcpFrameReader {
    pub fn new(stream: TcpStream) -> TcpFrameReader {
        TcpFrameReader { stream }
    }

    pub fn read_frame(&mut self) -> std::result::Result<BytePayload, TransportError> {
        let mut prefix_bytes = [0u8; FRAME_LENGTH_PREFIX_SIZE];
        self.stream.read_exact(&mut prefix_bytes)?;
        let prefix = LengthPrefix::decode(&prefix_bytes)?;
        let declared = prefix.as_usize();
        if declared == 0 || declared > MAX_MESSAGE_SIZE {
            return Err(TransportError::InvalidFrameLength {
                length: prefix.value,
            });
        }
        let mut body = vec![0u8; declared];
        self.stream.read_exact(&mut body)?;
        Ok(BytePayload::new(body))
    }

    pub fn read_message(
        &mut self,
    ) -> std::result::Result<dcn_protocol::messages::MessageEnvelope, TransportError> {
        let frame = self.read_frame()?;
        let envelope = MessageCodec::decode_envelope(&frame)?;
        Ok(envelope)
    }
}

impl fmt::Debug for TcpFrameReader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TcpFrameReader")
    }
}

/// Writes framed payloads to a TCP stream.
pub struct TcpFrameWriter {
    pub stream: TcpStream,
}

impl TcpFrameWriter {
    pub fn new(stream: TcpStream) -> TcpFrameWriter {
        TcpFrameWriter { stream }
    }

    pub fn write_frame(
        &mut self,
        payload: &BytePayload,
    ) -> std::result::Result<(), TransportError> {
        let framed = FrameEncoder::encode(payload);
        self.stream.write_all(framed.as_slice())?;
        self.stream.flush()?;
        Ok(())
    }

    pub fn write_message(
        &mut self,
        envelope: &dcn_protocol::messages::MessageEnvelope,
    ) -> std::result::Result<(), TransportError> {
        let payload = MessageCodec::encode_envelope(envelope);
        self.write_frame(&payload)
    }
}

impl fmt::Debug for TcpFrameWriter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TcpFrameWriter")
    }
}

/// Free functions operating on a borrowed stream, for callers that own the
/// `TcpStream` directly (the Zig code passed `std.net.Stream` around).
pub struct TcpStreamIO;

impl TcpStreamIO {
    pub fn write_frame(
        stream: &mut TcpStream,
        payload: &BytePayload,
    ) -> std::result::Result<(), TransportError> {
        let framed = FrameEncoder::encode(payload);
        stream.write_all(framed.as_slice())?;
        stream.flush()?;
        Ok(())
    }

    pub fn read_frame(stream: &mut TcpStream) -> std::result::Result<BytePayload, TransportError> {
        let mut prefix_bytes = [0u8; FRAME_LENGTH_PREFIX_SIZE];
        stream.read_exact(&mut prefix_bytes)?;
        let prefix = LengthPrefix::decode(&prefix_bytes)?;
        let declared = prefix.as_usize();
        if declared == 0 || declared > MAX_MESSAGE_SIZE {
            return Err(TransportError::InvalidFrameLength {
                length: prefix.value,
            });
        }
        let mut body = vec![0u8; declared];
        stream.read_exact(&mut body)?;
        Ok(BytePayload::new(body))
    }
}

impl fmt::Debug for TcpStreamIO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TcpStreamIO")
    }
}

impl Clone for TcpStreamIO {
    fn clone(&self) -> Self {
        TcpStreamIO
    }
}

impl Copy for TcpStreamIO {}

impl PartialEq for TcpStreamIO {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for TcpStreamIO {}

impl std::hash::Hash for TcpStreamIO {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        0u8.hash(state);
    }
}

impl Default for TcpStreamIO {
    fn default() -> Self {
        TcpStreamIO
    }
}
