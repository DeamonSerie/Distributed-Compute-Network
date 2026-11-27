//! The worker: detects its resources, announces itself, sends heartbeats and
//! runs tasks assigned by the coordinator.

pub mod beacon;
pub mod error;
pub mod executor;
pub mod heartbeat;
pub mod monitor;
pub mod worker;

pub use error::WorkerError;
pub use worker::run_worker;
