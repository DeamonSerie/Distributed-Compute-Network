//! Domain types shared by every crate in the workspace.
//!
//! This crate owns the nominal identifier types, the integer measures that
//! replace the `f64` fields of the Zig implementation, the wire enums and the
//! protocol constants. It depends on nothing else in the workspace.

pub mod admin_command;
pub mod bytes;
pub mod constants;
pub mod ids;
pub mod measures;
pub mod message_type;
pub mod network;
pub mod roles;
pub mod task_status;
