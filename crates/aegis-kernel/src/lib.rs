//! Deterministic authority checks for agent work.

#![forbid(unsafe_code)]

use aegis_types::{AgentId, Capability, TaskId, WorkPermit};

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

/// Identity and resource context for a requested agent action.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionContext<'a> {
    /// Authenticated agent identity supplied by the worker host.
    pub agent_id: &'a AgentId,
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
    /// Permit belongs to another agent.
    WrongAgent,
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
        if &permit.agent_id != action.agent_id {
            return Err(AuthorizationError::WrongAgent);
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

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use aegis_types::{AgentId, Capability, PermitId, TaskId, WorkPermit};

    use super::{
        ActionContext, AuthorizationError, AuthorityKernel, NonceStore, NonceStoreError,
        PermitVerifier,
    };

    struct AcceptSignatures;

    impl PermitVerifier for AcceptSignatures {
        fn verify(&self, _permit: &WorkPermit) -> bool {
            true
        }
    }

    #[derive(Default)]
    struct MemoryNonces(HashSet<String>);

    impl NonceStore for MemoryNonces {
        fn consume_once(
            &mut self,
            nonce: &str,
            _expires_at_unix: u64,
        ) -> Result<(), NonceStoreError> {
            if self.0.insert(nonce.to_owned()) {
                Ok(())
            } else {
                Err(NonceStoreError)
            }
        }
    }

    fn permit() -> WorkPermit {
        WorkPermit {
            permit_id: PermitId("permit-1".to_owned()),
            agent_id: AgentId("rust-worker-1".to_owned()),
            task_id: TaskId("task-1".to_owned()),
            repository: "KigHeart/QLB_AEGIS".to_owned(),
            branch: "work/task-1".to_owned(),
            capabilities: vec![Capability::WriteBranch],
            expires_at_unix: 2_000,
            nonce: "nonce-1".to_owned(),
            signature: vec![1],
        }
    }

    fn action<'a>(agent_id: &'a AgentId, task_id: &'a TaskId) -> ActionContext<'a> {
        ActionContext {
            agent_id,
            task_id,
            repository: "KigHeart/QLB_AEGIS",
            branch: "work/task-1",
            capability: Capability::WriteBranch,
            now_unix: 1_000,
        }
    }

    #[test]
    fn valid_scoped_permit_is_accepted_once() {
        let agent = AgentId("rust-worker-1".to_owned());
        let task = TaskId("task-1".to_owned());
        let mut kernel = AuthorityKernel::new(AcceptSignatures, MemoryNonces::default());
        let permit = permit();

        assert_eq!(kernel.authorize(&permit, &action(&agent, &task)), Ok(()));
        assert_eq!(
            kernel.authorize(&permit, &action(&agent, &task)),
            Err(AuthorizationError::ReplayOrJournalFailure)
        );
    }

    #[test]
    fn permit_cannot_be_used_by_another_agent() {
        let agent = AgentId("different-worker".to_owned());
        let task = TaskId("task-1".to_owned());
        let mut kernel = AuthorityKernel::new(AcceptSignatures, MemoryNonces::default());

        assert_eq!(
            kernel.authorize(&permit(), &action(&agent, &task)),
            Err(AuthorizationError::WrongAgent)
        );
    }
}
