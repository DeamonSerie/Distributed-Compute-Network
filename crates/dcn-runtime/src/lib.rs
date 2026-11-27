//! Runtime plumbing shared by the coordinator, worker and admin crates:
//! the monotonic clock, logging, filesystem access and locking.

pub mod clock;
pub mod fs;
pub mod locking;
pub mod logging;
