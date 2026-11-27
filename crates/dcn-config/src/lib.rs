//! Configuration loading, transcribed from `src/utils/config.zig`.
//!
//! The Zig `Config` had a `loadDefault` and a `loadFromFile` that parsed JSON.
//! Here the file is read through `dcn-runtime`'s `FsRoot`, parsed with the
//! hand-written JSON parser, and validated so a bad port or an unknown role is
//! reported instead of silently kept.

pub mod cli;
pub mod configuration;
pub mod error;
pub mod loader;

pub use cli::CommandLine;
pub use cli::ConfigPath;
pub use configuration::Configuration;
pub use error::ConfigError;
pub use loader::ConfigLoader;
pub use loader::ConfigOrigin;
