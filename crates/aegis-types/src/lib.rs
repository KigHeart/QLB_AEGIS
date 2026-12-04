//! Shared domain types for the AEGIS engineering runtime.

#![forbid(unsafe_code)]

/// Stable identifier for an engineering task.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct TaskId(pub String);

/// Stable identifier for an agent instance.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct AgentId(pub String);

/// Stable identifier for a work permit.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct PermitId(pub String);

/// Agent specialisation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AgentRole {
    /// Cryptographic architecture and security assumptions.
    CryptographyResearch,
    /// PQC, lattice analysis and cryptanalysis.
    PqcCryptanalysis,
    /// Zero-knowledge proof systems and composition.
    ZeroKnowledge,
    /// Protocol semantics and transaction design.
    ProtocolArchitecture,
    /// Rust implementation.
    RustEngineering,
    /// Formal methods and invariant verification.
    FormalVerification,
    /// Ledger and asset accounting.
    LedgerEngineering,
    /// Consensus and distributed systems.
    ConsensusEngineering,
    /// Wallet and key custody.
    WalletSecurity,
    /// Cryptographic inventory and migration.
    CryptoAgility,
    /// Independent adversarial testing.
    AdversarialVerification,
    /// Independent evidence review.
    Assurance,
}

/// A narrowly scoped action granted to an agent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    /// Read the assigned repository.
    ReadRepository,
    /// Write to the assigned branch and paths.
    WriteBranch,
    /// Execute approved tests.
    ExecuteTests,
    /// Run approved analysis tools.
    RunAnalysis,
    /// Submit a review or evidence package.
    SubmitEvidence,
    /// Approve an engineering gate.
    ApproveGate,
    /// Publish a release artifact.
    ReleaseArtifact,
}

/// Durable engineering task state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TaskState {
    /// Task has been proposed but not scheduled.
    Proposed,
    /// Dependencies and policy checks have passed.
    Ready,
    /// Work is in progress.
    Running,
    /// Work awaits independent review.
    AwaitingReview,
    /// Work is blocked by a dependency or finding.
    Blocked,
    /// Required acceptance evidence has been recorded.
    Accepted,
    /// Work has been rejected.
    Rejected,
    /// Work has been cancelled.
    Cancelled,
}

impl TaskState {
    /// Whether a transition from this state to another state is permitted.
    #[must_use]
    pub const fn can_transition_to(self, next: Self) -> bool {
        use TaskState::{
            Accepted, AwaitingReview, Blocked, Cancelled, Ready, Rejected, Running,
        };

        matches!(
            (self, next),
            (TaskState::Proposed, Ready | Cancelled)
                | (Ready, Running | Blocked | Cancelled)
                | (Running, AwaitingReview | Blocked | Cancelled)
                | (AwaitingReview, Accepted | Rejected | Blocked)
                | (Blocked, Ready | Cancelled)
                | (Rejected, Ready | Cancelled)
        )
    }
}

/// Evidence emitted by research, implementation or assurance work.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvidenceKind {
    /// Research finding or design rationale.
    ResearchNote,
    /// Reproducible test execution.
    TestRun,
    /// Adversarial attack or counterexample.
    AttackReport,
    /// Formal verification result.
    FormalResult,
    /// Independent review.
    IndependentReview,
    /// Build or release artifact.
    BuildArtifact,
}

/// Signed authority to perform a bounded unit of work.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkPermit {
    /// Permit identifier.
    pub permit_id: PermitId,
    /// Agent receiving authority.
    pub agent_id: AgentId,
    /// Task this permit authorises.
    pub task_id: TaskId,
    /// Exact repository scope.
    pub repository: String,
    /// Exact branch scope.
    pub branch: String,
    /// Permitted actions.
    pub capabilities: Vec<Capability>,
    /// Unix timestamp after which this permit is invalid.
    pub expires_at_unix: u64,
    /// Unique nonce used for replay prevention.
    pub nonce: String,
    /// Signature over the canonical permit representation.
    pub signature: Vec<u8>,
}

/// Immutable reference to an evidence artifact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvidenceRecord {
    /// Evidence identifier.
    pub evidence_id: String,
    /// Task supported by this evidence.
    pub task_id: TaskId,
    /// Evidence category.
    pub kind: EvidenceKind,
    /// Human-readable claim or artifact description.
    pub subject: String,
    /// Digest of the immutable artifact.
    pub artifact_digest: String,
    /// Agent that produced the evidence.
    pub producer: AgentId,
    /// Unix timestamp when the evidence was recorded.
    pub created_at_unix: u64,
}

#[cfg(test)]
mod tests {
    use super::TaskState;

    #[test]
    fn review_cannot_be_skipped() {
        assert!(!TaskState::Running.can_transition_to(TaskState::Accepted));
        assert!(TaskState::Running.can_transition_to(TaskState::AwaitingReview));
        assert!(TaskState::AwaitingReview.can_transition_to(TaskState::Accepted));
    }

    #[test]
    fn blocked_work_must_be_reopened_explicitly() {
        assert!(!TaskState::Blocked.can_transition_to(TaskState::Running));
        assert!(TaskState::Blocked.can_transition_to(TaskState::Ready));
    }
}
