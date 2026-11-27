//! The coordinator: accepts worker and admin connections, routes messages,
//! schedules tasks and runs maintenance.

pub mod coordinator;
pub mod discovery_service;
pub mod error;
pub mod handlers;
pub mod http_api;
pub mod maintenance;

pub use coordinator::Coordinator;
pub use coordinator::run_coordinator;
pub use error::CoordinatorError;
