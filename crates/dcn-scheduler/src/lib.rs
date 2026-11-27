//! Greedy scheduling, transcribed from `coordinator/scheduler.zig` and turned
//! into a pure planner.
//!
//! The Zig scheduler did IO (it sent the task to the worker from inside
//! `scheduleTask`), which made it impossible to test and hid the use-after-free
//! at `coordinator/main.zig:41`. Here every function returns a decision: which
//! node a task goes to, which tasks are timed out, which should be re-queued.
//! The caller (the coordinator) performs the IO and calls back into the state
//! store.

pub mod error;
pub mod outcome;
pub mod plan;

pub use outcome::TaskPlacement;
pub use outcome::TaskPlacementList;
pub use outcome::TimedOutTask;
pub use plan::Scheduler;
pub use error::SchedulerError;
