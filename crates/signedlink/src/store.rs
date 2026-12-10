//! The mandatory link store contract.
//!
//! Stateless signature verification alone does not make a link revocable or
//! single-use. Revocation and nonce consumption are enforced by the store.
//!
//! # Implementation obligations
//!
//! - Revocation and consumption must be atomic per code.
//! - SQL implementations must use parameterised queries, and Redis or other
//!   stores must use equivalent argument binding. Never concatenate a code, a
//!   token, or a claim into a command string.
//! - Failures must return [`LinkError::Store`]; a store must never panic.
//! - The store is the authority: an implementation may not rely on a client
//!   having checked a link.

use std::collections::HashMap;
use std::future::Future;
use std::sync::Mutex;

use crate::claims::SignedPayload;
use crate::code::Code;
use crate::error::LinkError;

/// Persistence required for revocation and single use.
pub trait LinkStore: Send + Sync {
    /// Stores or replaces the claims for a code.
    fn put(
        &self,
        code: &Code,
        claims: &SignedPayload,
    ) -> impl Future<Output = Result<(), LinkError>> + Send;

    /// Returns the active claims, or `None` for missing, revoked, or consumed
    /// codes. Use [`LinkStore::is_revoked`] and [`LinkStore::is_consumed`] to
    /// distinguish the three cases.
    fn get(
        &self,
        code: &Code,
    ) -> impl Future<Output = Result<Option<SignedPayload>, LinkError>> + Send;

    /// Revokes a code. Returns whether the code existed or is now revoked.
    fn revoke(&self, code: &Code) -> impl Future<Output = Result<bool, LinkError>> + Send;

    /// Atomically consumes a code. Returns `true` only for the first caller.
    fn consume(&self, code: &Code) -> impl Future<Output = Result<bool, LinkError>> + Send;

    /// Returns whether a code is revoked.
    ///
    /// The default reports `false`, which is only safe when the implementation
    /// removes revoked entries and treats `None` as revoked. Implement it when
    /// the three states must remain distinguishable.
    fn is_revoked(&self, _code: &Code) -> impl Future<Output = Result<bool, LinkError>> + Send {
        async { Ok(false) }
    }

    /// Returns whether a code was consumed.
    ///
    /// The default reports `false`; implement it to return a distinct
    /// [`LinkError::Consumed`] instead of [`LinkError::NotFound`].
    fn is_consumed(&self, _code: &Code) -> impl Future<Output = Result<bool, LinkError>> + Send {
        async { Ok(false) }
    }
}

/// One stored link: its code, the signed payload, and its terminal states.
#[derive(Debug, Clone)]
pub struct LinkRecord {
    /// Short code.
    pub code: String,
    /// Claims as signed.
    pub claims: SignedPayload,
    /// Whether the link was revoked.
    pub revoked: bool,
    /// Whether the link was consumed.
    pub consumed: bool,
}

impl LinkRecord {
    /// Returns the short code this record is filed under.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }
}

/// A bounded-scope in-memory store for examples and tests.
///
/// It is not a production store: entries are never evicted and the process owns
/// all state, so revocation does not survive a restart. It exists to show the
/// contract and to make the example runnable offline.
#[derive(Debug, Default)]
pub struct MemoryLinkStore {
    records: Mutex<HashMap<String, LinkRecord>>,
}

impl MemoryLinkStore {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn records(&self) -> Result<std::sync::MutexGuard<'_, HashMap<String, LinkRecord>>, LinkError> {
        self.records.lock().map_err(|_| LinkError::Store {
            detail: "link map is poisoned".to_string(),
        })
    }
}

impl LinkStore for MemoryLinkStore {
    async fn put(&self, code: &Code, claims: &SignedPayload) -> Result<(), LinkError> {
        let key = code.as_str().to_string();
        self.records()?.insert(
            key.clone(),
            LinkRecord {
                code: key,
                claims: claims.clone(),
                revoked: false,
                consumed: false,
            },
        );
        Ok(())
    }

    async fn get(&self, code: &Code) -> Result<Option<SignedPayload>, LinkError> {
        Ok(self
            .records()?
            .get(code.as_str())
            .filter(|record| !record.revoked && !record.consumed)
            .map(|record| record.claims.clone()))
    }

    async fn revoke(&self, code: &Code) -> Result<bool, LinkError> {
        match self.records()?.get_mut(code.as_str()) {
            Some(record) => {
                record.revoked = true;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn consume(&self, code: &Code) -> Result<bool, LinkError> {
        match self.records()?.get_mut(code.as_str()) {
            Some(record) if !record.revoked && !record.consumed => {
                record.consumed = true;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    async fn is_revoked(&self, code: &Code) -> Result<bool, LinkError> {
        Ok(self
            .records()?
            .get(code.as_str())
            .is_some_and(|record| record.revoked))
    }

    async fn is_consumed(&self, code: &Code) -> Result<bool, LinkError> {
        Ok(self
            .records()?
            .get(code.as_str())
            .is_some_and(|record| record.consumed))
    }
}
