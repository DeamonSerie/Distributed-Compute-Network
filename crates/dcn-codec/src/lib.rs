//! Big-endian binary primitives and JSON handling.
//!
//! The Zig implementation used `std.io.fixedBufferStream` for encoding and
//! `std.json` for the config, persistence and admin JSON. Both are written out
//! by hand here, so no serialization crate and no `#[derive]` is involved.

pub mod binary;
pub mod json;
