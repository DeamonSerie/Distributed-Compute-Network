//! Authentication failures.

use std::fmt;

/// What can go wrong authenticating a request.
pub enum AuthError {
    /// Authentication is enabled but no token was supplied.
    MissingToken,
    /// The supplied token is not known.
    InvalidToken { token: String },
    /// Authentication is disabled, so the operation is not gated.
    AuthenticationDisabled,
}

impl AuthError {
    pub fn message(&self) -> String {
        match self {
            AuthError::MissingToken => String::from("missing authentication token"),
            AuthError::InvalidToken { token } => {
                format!("unknown authentication token {:?}", token)
            }
            AuthError::AuthenticationDisabled => {
                String::from("authentication is disabled")
            }
        }
    }
}

impl fmt::Debug for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AuthError({:?})", self.message())
    }
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for AuthError {
    fn clone(&self) -> Self {
        match self {
            AuthError::MissingToken => AuthError::MissingToken,
            AuthError::InvalidToken { token } => AuthError::InvalidToken {
                token: token.clone(),
            },
            AuthError::AuthenticationDisabled => AuthError::AuthenticationDisabled,
        }
    }
}

impl PartialEq for AuthError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for AuthError {}

impl std::hash::Hash for AuthError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for AuthError {
    fn default() -> Self {
        AuthError::MissingToken
    }
}

impl std::error::Error for AuthError {}
