//! Persistence, transcribed from `coordinator/persistence.zig`.
//!
//! Tasks are saved as one JSON file per task, named `task_<id>.json`, below a
//! configurable directory. The Zig writer used `allocPrint` with a fixed
//! template and `std.json` on the way back; here both directions go through
//! the hand-written JSON codec so the format stays readable and unit-testable.

pub mod error;
pub mod record;
pub mod store;

pub use error::PersistenceError;
pub use record::PersistedNetworkState;
pub use record::PersistedTask;
pub use store::TaskStore;
