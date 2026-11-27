//! Admin console and coordinator client.

pub mod client;
pub mod console;
pub mod error;
pub mod rendering;

pub use client::CoordinatorClient;
pub use console::run_console;
pub use error::AdminError;
