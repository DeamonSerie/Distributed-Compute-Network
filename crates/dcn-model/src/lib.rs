//! The domain model: nodes, resources, tasks and their lifecycle types.
//!
//! Transcribed from `src/utils/types.zig`. Floats are gone (`RamKilobytes`,
//! `UtilizationBasisPoints`, ...), the nullable Zig fields are purpose-built
//! enums (`AssignmentState`, `ExecutionWindow`, `TargetSelection`,
//! `NodeLiveness`, `TaskOutcome`), and every struct gets hand-written trait
//! impls.

pub mod capacity;
pub mod info;
pub mod metrics;
pub mod node;
pub mod priority_entry;
pub mod requirements;
pub mod resources;
pub mod task;
