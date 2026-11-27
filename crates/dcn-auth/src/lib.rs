//! Authentication, transcribed from `src/utils/authentication.zig`.
//!
//! The Zig implementation issued and validated string tokens and kept an
//! `auth_enabled` flag. Here tokens are `ByteString`s and the store is
//! lock-free (a single `Vec` behind a `Lock`), so the coordinator can hand
//! out a snapshot of known tokens without holding the lock across a request.

pub mod error;
pub mod store;
pub mod token;

pub use error::AuthError;
pub use store::AuthTokenStore;
pub use token::AuthToken;
pub use token::AuthOutcome;
