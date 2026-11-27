//! Token store.

use std::fmt;
use std::sync::Arc;

use dcn_runtime::locking::Lock;

use crate::error::AuthError;
use crate::token::AuthToken;
use crate::token::AuthOutcome;

/// A store of known tokens, optionally enforced. The token list is shared
/// behind an `Arc`, so cloning the store (one per coordinator handler) keeps
/// one list.
pub struct AuthTokenStore {
    enabled: bool,
    tokens: Arc<Lock<Vec<AuthToken>>>,
}

impl AuthTokenStore {
    pub fn new(enabled: bool) -> AuthTokenStore {
        AuthTokenStore {
            enabled,
            tokens: Arc::new(Lock::new(Vec::new())),
        }
    }

    pub fn disabled() -> AuthTokenStore {
        AuthTokenStore::new(false)
    }

    pub fn enabled_with(tokens: Vec<AuthToken>) -> AuthTokenStore {
        AuthTokenStore {
            enabled: true,
            tokens: Arc::new(Lock::new(tokens)),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn issue(&self, token: AuthToken) {
        let mut tokens = self.tokens.lock();
        if !tokens.iter().any(|existing| existing == &token) {
            tokens.push(token);
        }
    }

    pub fn revoke(&self, token: &AuthToken) -> bool {
        let mut tokens = self.tokens.lock();
        let before = tokens.len();
        tokens.retain(|existing| existing != token);
        tokens.len() != before
    }

    pub fn validate(&self, token: Option<&AuthToken>) -> AuthOutcome {
        if !self.enabled {
            return AuthOutcome::Disabled;
        }
        match token {
            None => AuthOutcome::Rejected,
            Some(supplied) => {
                if self.tokens.lock().iter().any(|known| known == supplied) {
                    AuthOutcome::Accepted
                } else {
                    AuthOutcome::Rejected
                }
            }
        }
    }

    pub fn validate_or_error(&self, token: Option<&AuthToken>) -> std::result::Result<AuthOutcome, AuthError> {
        if !self.enabled {
            return Ok(AuthOutcome::Disabled);
        }
        match token {
            None => Err(AuthError::MissingToken),
            Some(supplied) => {
                if self.tokens.lock().iter().any(|known| known == supplied) {
                    Ok(AuthOutcome::Accepted)
                } else {
                    Err(AuthError::InvalidToken {
                        token: supplied.as_text(),
                    })
                }
            }
        }
    }

    pub fn known_count(&self) -> usize {
        self.tokens.lock().len()
    }

    pub fn snapshot(&self) -> Vec<AuthToken> {
        self.tokens.lock().clone()
    }
}

impl fmt::Debug for AuthTokenStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthTokenStore")
            .field("enabled", &self.enabled)
            .field("tokens", &self.known_count())
            .finish()
    }
}

impl Clone for AuthTokenStore {
    fn clone(&self) -> Self {
        AuthTokenStore {
            enabled: self.enabled,
            tokens: Arc::clone(&self.tokens),
        }
    }
}

impl PartialEq for AuthTokenStore {
    fn eq(&self, other: &Self) -> bool {
        self.enabled == other.enabled && self.known_count() == other.known_count()
    }
}

impl Eq for AuthTokenStore {}

impl std::hash::Hash for AuthTokenStore {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.enabled.hash(state);
        self.known_count().hash(state);
    }
}

impl Default for AuthTokenStore {
    fn default() -> Self {
        AuthTokenStore::disabled()
    }
}
