//! Durable [`EventStore`] backed by a hash-chained journal file.

use std::collections::HashMap;
use std::path::Path;

use aegis_types::TaskId;
use aegis_workflow::{EventEnvelope, EventStore, EventStoreError, WorkflowEvent};

use crate::codec::{decode_envelope, encode_envelope, event_task_id};
use crate::error::{CorruptionKind, JournalError};
use crate::frame::{JournalStream, Link};
use crate::log::{HashChainLog, Recovery};

/// Workflow event store that persists every event before acknowledging it.
///
/// All streams share one append-only file; per-task revisions are validated on open and on
/// every append. The full history is held in memory for reads, so this suits the bounded
/// event volume of engineering workflows, not unbounded logs.
#[derive(Debug)]
pub struct DurableEventStore {
    log: HashChainLog,
    streams: HashMap<TaskId, Vec<EventEnvelope>>,
}

impl DurableEventStore {
    /// Open or create the event journal at `path`, verifying its hash chain and every event.
    pub fn open(path: &Path) -> Result<(Self, Recovery), JournalError> {
        let (log, payloads, recovery) = HashChainLog::open(path, JournalStream::Events)?;
        let mut streams: HashMap<TaskId, Vec<EventEnvelope>> = HashMap::new();
        for (index, payload) in payloads.iter().enumerate() {
            let record_index = index as u64;
            let envelope = decode_envelope(payload).map_err(|_| JournalError::Corrupt {
                record_index,
                kind: CorruptionKind::InvalidPayload,
            })?;
            let stream = streams
                .entry(event_task_id(&envelope.event).clone())
                .or_default();
            if envelope.revision != stream.len() as u64 + 1 {
                return Err(JournalError::Corrupt {
                    record_index,
                    kind: CorruptionKind::RevisionGap,
                });
            }
            stream.push(envelope);
        }
        Ok((Self { log, streams }, recovery))
    }

    /// Verify an event journal file without locking or modifying it.
    pub fn verify(path: &Path) -> Result<crate::VerifyReport, JournalError> {
        HashChainLog::verify(path, JournalStream::Events)
    }

    /// Chain head after the last event; anchor it outside this file to detect rewrites.
    #[must_use]
    pub const fn head(&self) -> Link {
        self.log.head()
    }

    /// Total number of events across all tasks.
    #[must_use]
    pub const fn event_count(&self) -> u64 {
        self.log.records()
    }
}

impl EventStore for DurableEventStore {
    fn load(&self, task_id: &TaskId) -> Result<Vec<EventEnvelope>, EventStoreError> {
        Ok(self.streams.get(task_id).cloned().unwrap_or_default())
    }

    /// Append atomically: the event is durable on disk before it becomes visible to readers.
    ///
    /// Returns [`EventStoreError::Conflict`] if `expected_revision` is stale or the event
    /// belongs to a different task than `task_id`, and [`EventStoreError::Unavailable`] if the
    /// write failed. After a failed write the store may refuse further appends until reopened.
    fn append(
        &mut self,
        task_id: &TaskId,
        expected_revision: u64,
        event: WorkflowEvent,
    ) -> Result<EventEnvelope, EventStoreError> {
        if event_task_id(&event) != task_id {
            return Err(EventStoreError::Conflict);
        }
        let current = self.streams.get(task_id).map_or(0, Vec::len) as u64;
        if expected_revision != current {
            return Err(EventStoreError::Conflict);
        }
        let envelope = EventEnvelope {
            revision: current + 1,
            event,
        };
        self.log
            .append(&encode_envelope(&envelope))
            .map_err(|_| EventStoreError::Unavailable)?;
        self.streams
            .entry(task_id.clone())
            .or_default()
            .push(envelope.clone());
        Ok(envelope)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use aegis_types::{AgentId, TaskId, TaskState};
    use aegis_workflow::{EventStore, EventStoreError, WorkflowEngine, WorkflowEvent};

    use super::DurableEventStore;
    use crate::error::{CorruptionKind, JournalError};
    use crate::test_support::TempDir;

    fn created(task: &str) -> (TaskId, WorkflowEvent) {
        let task_id = TaskId(task.into());
        let event = WorkflowEvent::TaskCreated {
            task_id: task_id.clone(),
            created_at_unix: 10,
        };
        (task_id, event)
    }

    #[test]
    fn append_assigns_revisions_and_persists_across_reopen() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        let (task_id, event) = created("a");
        {
            let (mut store, _) = DurableEventStore::open(&path).expect("open");
            let first = store.append(&task_id, 0, event.clone()).expect("append");
            assert_eq!(first.revision, 1);
            assert_eq!(store.load(&task_id).expect("load"), vec![first]);
            assert_eq!(store.event_count(), 1);
        }
        let (store, recovery) = DurableEventStore::open(&path).expect("reopen");
        assert_eq!(recovery.records, 1);
        let loaded = store.load(&task_id).expect("load");
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].event, event);
        assert!(
            store
                .load(&TaskId("unknown".into()))
                .expect("load")
                .is_empty()
        );
    }

    #[test]
    fn stale_revision_and_foreign_event_are_conflicts_and_write_nothing() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        let (task_id, event) = created("a");
        let (_, other_event) = created("b");
        let (mut store, _) = DurableEventStore::open(&path).expect("open");
        store.append(&task_id, 0, event.clone()).expect("append");

        assert_eq!(
            store.append(&task_id, 0, event).unwrap_err(),
            EventStoreError::Conflict
        );
        assert_eq!(
            store.append(&task_id, 1, other_event).unwrap_err(),
            EventStoreError::Conflict
        );
        assert_eq!(store.event_count(), 1);
        assert_eq!(store.load(&task_id).expect("load").len(), 1);
    }

    #[test]
    fn interleaved_tasks_keep_independent_revisions() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        {
            let (mut store, _) = DurableEventStore::open(&path).expect("open");
            let (a, ea) = created("a");
            let (b, eb) = created("b");
            store.append(&a, 0, ea).expect("a1");
            store.append(&b, 0, eb).expect("b1");
            store
                .append(
                    &a,
                    1,
                    WorkflowEvent::StateChanged {
                        task_id: a.clone(),
                        from: TaskState::Proposed,
                        to: TaskState::Ready,
                        actor: AgentId("director".into()),
                        reason: "ready".into(),
                    },
                )
                .expect("a2");
        }
        let (store, _) = DurableEventStore::open(&path).expect("reopen");
        assert_eq!(store.load(&TaskId("a".into())).expect("a").len(), 2);
        assert_eq!(store.load(&TaskId("b".into())).expect("b").len(), 1);
        assert_eq!(store.event_count(), 3);
    }

    #[test]
    fn open_rejects_revision_gap_even_with_a_valid_hash_chain() {
        use crate::codec::encode_envelope;
        use crate::frame::JournalStream;
        use crate::log::HashChainLog;
        use aegis_workflow::EventEnvelope;

        let dir = TempDir::new();
        let path = dir.file("events.journal");
        let (_, event) = created("a");
        {
            let (mut log, ..) = HashChainLog::open(&path, JournalStream::Events).expect("open");
            // Correctly chained, but revision 2 is the first event of the task.
            let envelope = EventEnvelope { revision: 2, event };
            log.append(&encode_envelope(&envelope)).expect("append");
        }
        assert_eq!(
            DurableEventStore::open(&path).unwrap_err(),
            JournalError::Corrupt {
                record_index: 0,
                kind: CorruptionKind::RevisionGap
            }
        );
    }

    #[test]
    fn open_rejects_undecodable_payload_with_a_valid_hash_chain() {
        use crate::frame::JournalStream;
        use crate::log::HashChainLog;

        let dir = TempDir::new();
        let path = dir.file("events.journal");
        {
            let (mut log, ..) = HashChainLog::open(&path, JournalStream::Events).expect("open");
            log.append(b"not an event").expect("append");
        }
        assert_eq!(
            DurableEventStore::open(&path).unwrap_err(),
            JournalError::Corrupt {
                record_index: 0,
                kind: CorruptionKind::InvalidPayload
            }
        );
    }

    #[test]
    fn tampering_with_a_stored_event_is_detected() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        let (task_id, event) = created("a");
        {
            let (mut store, _) = DurableEventStore::open(&path).expect("open");
            store.append(&task_id, 0, event).expect("append");
        }
        let mut bytes = fs::read(&path).expect("read");
        let last_payload_byte = bytes.len() - 32 - 1;
        bytes[last_payload_byte] ^= 1;
        fs::write(&path, bytes).expect("write");
        assert!(matches!(
            DurableEventStore::open(&path),
            Err(JournalError::Corrupt {
                kind: CorruptionKind::HashMismatch,
                ..
            })
        ));
    }

    #[test]
    fn workflow_engine_state_is_recovered_from_the_journal() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        let task_id = TaskId("TR-006".into());
        let before = {
            let (store, _) = DurableEventStore::open(&path).expect("open");
            let mut engine = WorkflowEngine::new(store);
            engine.create_task(task_id.clone(), 100).expect("create");
            engine
                .transition(
                    &task_id,
                    TaskState::Ready,
                    AgentId("director".into()),
                    "dependencies met".into(),
                )
                .expect("ready");
            engine
                .transition(
                    &task_id,
                    TaskState::Running,
                    AgentId("director".into()),
                    "started".into(),
                )
                .expect("running")
        };
        assert_eq!(before.state, TaskState::Running);

        let (store, recovery) = DurableEventStore::open(&path).expect("reopen");
        assert_eq!(recovery.records, 3);
        let engine = WorkflowEngine::new(store);
        let after = engine.snapshot(&task_id).expect("snapshot");
        assert_eq!(after, before);
    }

    #[test]
    fn verify_reports_head_matching_the_open_store() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        let (task_id, event) = created("a");
        let head = {
            let (mut store, _) = DurableEventStore::open(&path).expect("open");
            store.append(&task_id, 0, event).expect("append");
            store.head()
        };
        let report = DurableEventStore::verify(&path).expect("verify");
        assert_eq!(report.records, 1);
        assert_eq!(report.head, head);
        assert_eq!(report.torn_bytes, 0);
    }
}
