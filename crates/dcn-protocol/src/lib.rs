//! The frozen v1 DCN wire protocol.
//!
//! Byte-for-byte compatible with the Zig implementation: a `u32` big-endian
//! length prefix in front of every frame, then an envelope of
//! `u8 message_type`, `u32 sender_id len` + bytes, `i64 timestamp`,
//! `u32 payload len` + bytes.
//!
//! The golden byte vectors in `serialization.rs` were transcribed from
//! `src/protocol/serialization.zig`; they pin the layout so the v1 format
//! cannot drift.

pub mod error;
pub mod framing;
pub mod messages;
pub mod serialization;
