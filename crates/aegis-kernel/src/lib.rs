//! Deterministic authority checks for agent work.

#![forbid(unsafe_code)]

use aegis_types::{Capability, TaskId, WorkPermit};

/// Permit signature verification is supplied by a separately reviewed implementation.
pub trait PermitVerifier {
    /// Verify the signature over the canonical permit representation.
    fn verify(&self, permit: &WorkPermit) -> bool;
}

/// Error returned when a nonce cannot be consumed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NonceStoreError;

/// Durable, atomic nonce consumption prevents permit replay.
pub trait NonceStore {
    /// Consume a nonce once. Implementations must be durable and concurrency-safe.
    fn consume_once(
        &mut self,
        nonce: &str,
        expires_at_unix: u64,
    ) -> Result<(), NonceStoreError>;
}

/// Context requested by an agent action.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionContext<'a> {
    /// Task being acted upon.
    pub task_id: &'a TaskId,
    /// Repository being accessed.
    pub repository: &'a str,
    /// Branch being accessed.
    pub branch: &'a str,
    /// Action being requested.
    pub capability: Capability,
    /// Current trusted Unix timestamp.
    pub now_unix: u64,
}

/// Reason an action was denied.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthorizationError {
    /// Permit signature is invalid.
    InvalidSignature,
    /// Permit has expired.
    Expired,
    /// Permit is for another task.
    WrongTask,
    /// Repository scope does not match.
    WrongRepository,
    /// Branch scope does not match.
    WrongBranch,
    /// Requested capability was not granted.
    CapabilityDenied,
    /// Permit nonce was already consumed or could not be persisted.
    ReplayOrJournalFailure,
}

/// Deterministic policy gate. It does not execute tools or call language models.
pub struct AuthorityKernel<V, N> {
    verifier: V,
    nonces: N,
}

impl<V, N> AuthorityKernel<V, N>
where
    V: PermitVerifier,
    N: NonceStore,
{
    /// Construct the kernel with explicit signature and durable nonce services.
    #[must_use]
    pub const fn new(verifier: V, nonces: N) -> Self {
        Self { verifier, nonces }
    }

    /// Authorise one action and atomically consume the permit nonce.
    pub fn authorize(
        &mut self,
        permit: &WorkPermit,
        action: &ActionContext<'_>,
    ) -> Result<(), AuthorizationError> {
        if !self.verifier.verify(permit) {
            return Err(AuthorizationError::InvalidSignature);
        }
        if action.now_unix >= permit.expires_at_unix {
            return Err(AuthorizationError::Expired);
        }
        if &permit.task_id != action.task_id {
            return Err(AuthorizationError::WrongTask);
        }
        if permit.repository != action.repository {
            return Err(AuthorizationError::WrongRepository);
        }
        if permit.branch != action.branch {
            return Err(AuthorizationError::WrongBranch);
        }
        if !permit.capabilities.contains(&action.capability) {
            return Err(AuthorizationError::CapabilityDenied);
        }

        self.nonces
            .consume_once(&permit.nonce, permit.expires_at_unix)
            .map_err(|_| AuthorizationError::ReplayOrJournalFailure)
    }
}
