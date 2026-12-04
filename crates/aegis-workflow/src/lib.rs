//! Deterministic workflow state machine over an append-only event-store contract.
//!
//! This crate defines the workflow semantics. A production event store must provide
//! durable, atomic compare-and-append operations; the test store below is not durable.

#![forbid(unsafe_code)]

use aegis_types::{AgentId, AgentRole, EvidenceRecord, TaskId, TaskState};

/// Event emitted during a task's lifecycle.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WorkflowEvent {
    /// Create a task in the proposed state.
    TaskCreated {
        /// Task identifier.
        task_id: TaskId,
        /// Creation time in Unix seconds.
        created_at_unix: u64,
    },
    /// Change the task state.
    StateChanged {
        /// Task identifier.
        task_id: TaskId,
        /// Previous state.
        from: TaskState,
        /// Requested next state.
        to: TaskState,
        /// Actor responsible for the transition.
        actor: AgentId,
        /// Reason for the transition.
        reason: String,
    },
    /// Attach immutable evidence metadata to the task.
    EvidenceRecorded {
        /// Task identifier.
        task_id: TaskId,
        /// Evidence record.
        evidence: EvidenceRecord,
    },
    /// Assign a specialist agent to the task.
    AgentAssigned {
        /// Task identifier.
        task_id: TaskId,
        /// Assigned agent.
        agent_id: AgentId,
        /// Agent specialisation.
        role: AgentRole,
    },
}

impl WorkflowEvent {
    fn task_id(&self) -> &TaskId {
        match self {
            Self::TaskCreated { task_id, .. }
            | Self::StateChanged { task_id, .. }
            | Self::EvidenceRecorded { task_id, .. }
            | Self::AgentAssigned { task_id, .. } => task_id,
        }
    }
}

/// Ordered event with its task-local revision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EventEnvelope {
    /// Monotonically increasing task-local revision, starting at one.
    pub revision: u64,
    /// Event payload.
    pub event: WorkflowEvent,
}

/// Specialist assigned to a task.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentAssignment {
    /// Agent identity.
    pub agent_id: AgentId,
    /// Agent specialisation.
    pub role: AgentRole,
}

/// Reconstructed task state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskSnapshot {
    /// Task identifier.
    pub task_id: TaskId,
    /// Current lifecycle state.
    pub state: TaskState,
    /// Latest event revision.
    pub revision: u64,
    /// Evidence attached to the task.
    pub evidence: Vec<EvidenceRecord>,
    /// Assigned specialists.
    pub assignments: Vec<AgentAssignment>,
}

/// Event-store failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventStoreError {
    /// Expected revision did not match the current stream revision.
    Conflict,
    /// Storage operation failed.
    Unavailable,
}

/// Append-only storage contract.
///
/// Production implementations must persist the event and revision atomically,
/// enforce one writer per revision, and make committed events recoverable.
pub trait EventStore {
    /// Load the complete ordered event stream for a task.
    fn load(&self, task_id: &TaskId) -> Result<Vec<EventEnvelope>, EventStoreError>;

    /// Append only if the stream is currently at the expected revision.
    fn append(
        &mut self,
        task_id: &TaskId,
        expected_revision: u64,
        event: WorkflowEvent,
    ) -> Result<EventEnvelope, EventStoreError>;
}

/// Workflow operation failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkflowError {
    /// Task already exists.
    AlreadyExists,
    /// Task does not exist.
    NotFound,
    /// Requested state transition is invalid.
    InvalidTransition,
    /// Event stream is malformed or inconsistent.
    CorruptHistory,
    /// Evidence belongs to a different task.
    EvidenceTaskMismatch,
    /// Underlying event store failed.
    Store(EventStoreError),
}

impl From<EventStoreError> for WorkflowError {
    fn from(value: EventStoreError) -> Self {
        Self::Store(value)
    }
}

/// Workflow service that reconstructs state from the event stream.
pub struct WorkflowEngine<S> {
    store: S,
}

impl<S: EventStore> WorkflowEngine<S> {
    /// Construct a workflow engine over an event store.
    #[must_use]
    pub const fn new(store: S) -> Self {
        Self { store }
    }

    /// Create a task.
    pub fn create_task(
        &mut self,
        task_id: TaskId,
        created_at_unix: u64,
    ) -> Result<TaskSnapshot, WorkflowError> {
        if !self.store.load(&task_id)?.is_empty() {
            return Err(WorkflowError::AlreadyExists);
        }

        self.store.append(
            &task_id,
            0,
            WorkflowEvent::TaskCreated {
                task_id: task_id.clone(),
                created_at_unix,
            },
        )?;
        self.snapshot(&task_id)
    }

    /// Move a task through an explicitly permitted state transition.
    pub fn transition(
        &mut self,
        task_id: &TaskId,
        next: TaskState,
        actor: AgentId,
        reason: String,
    ) -> Result<TaskSnapshot, WorkflowError> {
        let current = self.snapshot(task_id)?;
        if !current.state.can_transition_to(next) {
            return Err(WorkflowError::InvalidTransition);
        }

        self.store.append(
            task_id,
            current.revision,
            WorkflowEvent::StateChanged {
                task_id: task_id.clone(),
                from: current.state,
                to: next,
                actor,
                reason,
            },
        )?;
        self.snapshot(task_id)
    }

    /// Attach evidence metadata to a task.
    pub fn record_evidence(
        &mut self,
        task_id: &TaskId,
        evidence: EvidenceRecord,
    ) -> Result<TaskSnapshot, WorkflowError> {
        if &evidence.task_id != task_id {
            return Err(WorkflowError::EvidenceTaskMismatch);
        }

        let current = self.snapshot(task_id)?;
        self.store.append(
            task_id,
            current.revision,
            WorkflowEvent::EvidenceRecorded {
                task_id: task_id.clone(),
                evidence,
            },
        )?;
        self.snapshot(task_id)
    }

    /// Assign a specialist agent to a task.
    pub fn assign_agent(
        &mut self,
        task_id: &TaskId,
        agent_id: AgentId,
        role: AgentRole,
    ) -> Result<TaskSnapshot, WorkflowError> {
        let current = self.snapshot(task_id)?;
        self.store.append(
            task_id,
            current.revision,
            WorkflowEvent::AgentAssigned {
                task_id: task_id.clone(),
                agent_id,
                role,
            },
        )?;
        self.snapshot(task_id)
    }

    /// Reconstruct a task by replaying its complete event stream.
    pub fn snapshot(&self, task_id: &TaskId) -> Result<TaskSnapshot, WorkflowError> {
        let events = self.store.load(task_id)?;
        replay(task_id, &events)
    }

    /// Return the underlying store.
    #[must_use]
    pub fn into_store(self) -> S {
        self.store
    }
}

/// Rebuild a task snapshot and validate event order and state transitions.
pub fn replay(task_id: &TaskId, events: &[EventEnvelope]) -> Result<TaskSnapshot, WorkflowError> {
    let Some(first) = events.first() else {
        return Err(WorkflowError::NotFound);
    };

    let WorkflowEvent::TaskCreated {
        task_id: created_id,
        ..
    } = &first.event
    else {
        return Err(WorkflowError::CorruptHistory);
    };
    if created_id != task_id || first.revision != 1 {
        return Err(WorkflowError::CorruptHistory);
    }

    let mut snapshot = TaskSnapshot {
        task_id: task_id.clone(),
        state: TaskState::Proposed,
        revision: 1,
        evidence: Vec::new(),
        assignments: Vec::new(),
    };

    for envelope in events.iter().skip(1) {
        if envelope.revision != snapshot.revision + 1 || envelope.event.task_id() != task_id {
            return Err(WorkflowError::CorruptHistory);
        }

        match &envelope.event {
            WorkflowEvent::TaskCreated { .. } => {
                return Err(WorkflowError::CorruptHistory);
            }
            WorkflowEvent::StateChanged { from, to, .. } => {
                if *from != snapshot.state || !snapshot.state.can_transition_to(*to) {
                    return Err(WorkflowError::CorruptHistory);
                }
                snapshot.state = *to;
            }
            WorkflowEvent::EvidenceRecorded { evidence, .. } => {
                if &evidence.task_id != task_id {
                    return Err(WorkflowError::CorruptHistory);
                }
                snapshot.evidence.push(evidence.clone());
            }
            WorkflowEvent::AgentAssigned { agent_id, role, .. } => {
                snapshot.assignments.push(AgentAssignment {
                    agent_id: agent_id.clone(),
                    role: *role,
                });
            }
        }

        snapshot.revision = envelope.revision;
    }

    Ok(snapshot)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use aegis_types::{AgentId, AgentRole, TaskId, TaskState};

    use super::{
        EventEnvelope, EventStore, EventStoreError, WorkflowEngine, WorkflowError, WorkflowEvent,
    };

    #[derive(Default)]
    struct TestStore(BTreeMap<TaskId, Vec<EventEnvelope>>);

    impl EventStore for TestStore {
        fn load(&self, task_id: &TaskId) -> Result<Vec<EventEnvelope>, EventStoreError> {
            Ok(self.0.get(task_id).cloned().unwrap_or_default())
        }

        fn append(
            &mut self,
            task_id: &TaskId,
            expected_revision: u64,
            event: WorkflowEvent,
        ) -> Result<EventEnvelope, EventStoreError> {
            let stream = self.0.entry(task_id.clone()).or_default();
            if stream.len() as u64 != expected_revision {
                return Err(EventStoreError::Conflict);
            }

            let envelope = EventEnvelope {
                revision: expected_revision + 1,
                event,
            };
            stream.push(envelope.clone());
            Ok(envelope)
        }
    }

    #[test]
    fn task_lifecycle_is_replayed_from_events() {
        let task = TaskId("crypto-redesign".to_owned());
        let actor = AgentId("workflow-controller".to_owned());
        let mut engine = WorkflowEngine::new(TestStore::default());

        engine.create_task(task.clone(), 100).expect("create");
        engine
            .transition(
                &task,
                TaskState::Ready,
                actor.clone(),
                "Dependencies met".to_owned(),
            )
            .expect("ready");
        engine
            .assign_agent(
                &task,
                AgentId("pqc-researcher".to_owned()),
                AgentRole::PqcCryptanalysis,
            )
            .expect("assign");
        engine
            .transition(
                &task,
                TaskState::Running,
                actor,
                "Begin research".to_owned(),
            )
            .expect("running");

        let snapshot = engine.snapshot(&task).expect("replay");
        assert_eq!(snapshot.state, TaskState::Running);
        assert_eq!(snapshot.revision, 4);
        assert_eq!(snapshot.assignments.len(), 1);
    }

    #[test]
    fn invalid_transition_does_not_append_an_event() {
        let task = TaskId("private-spend-proof".to_owned());
        let mut engine = WorkflowEngine::new(TestStore::default());
        engine.create_task(task.clone(), 100).expect("create");

        assert_eq!(
            engine.transition(
                &task,
                TaskState::Accepted,
                AgentId("worker".to_owned()),
                "Attempt to skip review".to_owned(),
            ),
            Err(WorkflowError::InvalidTransition)
        );
        assert_eq!(engine.snapshot(&task).expect("snapshot").revision, 1);
    }

    #[test]
    fn duplicate_task_creation_is_rejected() {
        let task = TaskId("task-duplicate".to_owned());
        let mut engine = WorkflowEngine::new(TestStore::default());
        engine.create_task(task.clone(), 100).expect("create");

        assert_eq!(
            engine.create_task(task, 101),
            Err(WorkflowError::AlreadyExists)
        );
    }
}
