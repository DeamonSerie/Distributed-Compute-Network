//! Tokens and validation outcomes.

use std::fmt;

use dcn_base::bytes::ByteString;

/// An opaque bearer token.
pub struct AuthToken {
    pub value: ByteString,
}

impl AuthToken {
    pub fn new(value: ByteString) -> AuthToken {
        AuthToken { value }
    }

    pub fn from_text(text: &str) -> AuthToken {
        AuthToken {
            value: ByteString::from_text(text),
        }
    }

    pub fn as_text(&self) -> String {
        self.value.as_text().into_owned()
    }

    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }
}

impl fmt::Debug for AuthToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AuthToken({:?})", self.as_text())
    }
}

impl Clone for AuthToken {
    fn clone(&self) -> Self {
        AuthToken {
            value: self.value.clone(),
        }
    }
}

impl PartialEq for AuthToken {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for AuthToken {}

impl std::hash::Hash for AuthToken {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Default for AuthToken {
    fn default() -> Self {
        AuthToken {
            value: ByteString::default(),
        }
    }
}

/// The result of validating a token.
pub enum AuthOutcome {
    /// Authentication is disabled, so the request is allowed through.
    Disabled,
    /// The token is known and accepted.
    Accepted,
    /// The token is missing or unknown.
    Rejected,
}

impl AuthOutcome {
    pub fn is_accepted(self) -> bool {
        matches!(self, AuthOutcome::Accepted | AuthOutcome::Disabled)
    }

    pub fn as_label(self) -> &'static str {
        match self {
            AuthOutcome::Disabled => "disabled",
            AuthOutcome::Accepted => "accepted",
            AuthOutcome::Rejected => "rejected",
        }
    }
}

impl fmt::Debug for AuthOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AuthOutcome::{}", self.as_label())
    }
}

impl Clone for AuthOutcome {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for AuthOutcome {}

impl PartialEq for AuthOutcome {
    fn eq(&self, other: &Self) -> bool {
        self.as_label() == other.as_label()
    }
}

impl Eq for AuthOutcome {}

impl std::hash::Hash for AuthOutcome {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_label().hash(state);
    }
}

impl Default for AuthOutcome {
    fn default() -> Self {
        AuthOutcome::Rejected
    }
}
