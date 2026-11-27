//! The coordinator's node and task tables.
//!
//! `state.zig` kept two hash maps behind a spinlock and handed out pointers
//! into them. Every read here takes one short lock and returns owned snapshots,
//! sorted by id, so no caller can observe a half-updated table and scheduling
//! is reproducible.

pub mod error;
pub mod network_state;
pub mod outcome;
pub mod stats;
pub mod tables;

pub use error::StateError;
pub use network_state::NetworkState;
pub use outcome::HeartbeatRecording;
pub use stats::ClusterStats;
pub use tables::NetworkTables;
