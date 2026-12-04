//! Canonical binary encoding of journal records.
//!
//! Integers are little-endian; strings and byte strings are `u32` length-prefixed UTF-8 / raw
//! bytes. Enum variants use explicit one-byte codes defined here, never discriminants, and the
//! `match` arms are exhaustive so adding a variant upstream fails to compile until a code is
//! assigned. Codes are append-only: never renumber or reuse one.

use aegis_types::{AgentId, AgentRole, EvidenceKind, EvidenceRecord, TaskId, TaskState};
use aegis_workflow::{EventEnvelope, WorkflowEvent};

/// A payload could not be decoded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct DecodeError;

pub(crate) struct Writer(Vec<u8>);

impl Writer {
    pub(crate) const fn new() -> Self {
        Self(Vec::new())
    }

    pub(crate) fn u8(&mut self, value: u8) {
        self.0.push(value);
    }

    pub(crate) fn u64(&mut self, value: u64) {
        self.0.extend_from_slice(&value.to_le_bytes());
    }

    pub(crate) fn str(&mut self, value: &str) {
        // Strings longer than u32::MAX cannot fit in a record (MAX_PAYLOAD_LEN is 1 MiB); the
        // frame encoder rejects the oversized payload, so saturating here is safe.
        let len = u32::try_from(value.len()).unwrap_or(u32::MAX);
        self.0.extend_from_slice(&len.to_le_bytes());
        self.0.extend_from_slice(value.as_bytes());
    }

    pub(crate) fn finish(self) -> Vec<u8> {
        self.0
    }
}

pub(crate) struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    pub(crate) const fn new(bytes: &'a [u8]) -> Self {
        Self(bytes)
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], DecodeError> {
        if self.0.len() < len {
            return Err(DecodeError);
        }
        let (head, tail) = self.0.split_at(len);
        self.0 = tail;
        Ok(head)
    }

    pub(crate) fn u8(&mut self) -> Result<u8, DecodeError> {
        Ok(self.take(1)?[0])
    }

    pub(crate) fn u64(&mut self) -> Result<u64, DecodeError> {
        let bytes: [u8; 8] = self.take(8)?.try_into().map_err(|_| DecodeError)?;
        Ok(u64::from_le_bytes(bytes))
    }

    pub(crate) fn str(&mut self) -> Result<String, DecodeError> {
        let bytes: [u8; 4] = self.take(4)?.try_into().map_err(|_| DecodeError)?;
        let len = usize::try_from(u32::from_le_bytes(bytes)).map_err(|_| DecodeError)?;
        // `take` bounds `len` by the remaining input, so a hostile length cannot allocate.
        let raw = self.take(len)?;
        String::from_utf8(raw.to_vec()).map_err(|_| DecodeError)
    }

    pub(crate) fn finish(self) -> Result<(), DecodeError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(DecodeError)
        }
    }
}

const fn state_code(state: TaskState) -> u8 {
    match state {
        TaskState::Proposed => 1,
        TaskState::Ready => 2,
        TaskState::Running => 3,
        TaskState::AwaitingReview => 4,
        TaskState::Blocked => 5,
        TaskState::Accepted => 6,
        TaskState::Rejected => 7,
        TaskState::Cancelled => 8,
    }
}

const fn state_from_code(code: u8) -> Result<TaskState, DecodeError> {
    Ok(match code {
        1 => TaskState::Proposed,
        2 => TaskState::Ready,
        3 => TaskState::Running,
        4 => TaskState::AwaitingReview,
        5 => TaskState::Blocked,
        6 => TaskState::Accepted,
        7 => TaskState::Rejected,
        8 => TaskState::Cancelled,
        _ => return Err(DecodeError),
    })
}

const fn role_code(role: AgentRole) -> u8 {
    match role {
        AgentRole::CryptographyResearch => 1,
        AgentRole::PqcCryptanalysis => 2,
        AgentRole::ZeroKnowledge => 3,
        AgentRole::ProtocolArchitecture => 4,
        AgentRole::RustEngineering => 5,
        AgentRole::FormalVerification => 6,
        AgentRole::LedgerEngineering => 7,
        AgentRole::ConsensusEngineering => 8,
        AgentRole::WalletSecurity => 9,
        AgentRole::CryptoAgility => 10,
        AgentRole::AdversarialVerification => 11,
        AgentRole::Assurance => 12,
    }
}

const fn role_from_code(code: u8) -> Result<AgentRole, DecodeError> {
    Ok(match code {
        1 => AgentRole::CryptographyResearch,
        2 => AgentRole::PqcCryptanalysis,
        3 => AgentRole::ZeroKnowledge,
        4 => AgentRole::ProtocolArchitecture,
        5 => AgentRole::RustEngineering,
        6 => AgentRole::FormalVerification,
        7 => AgentRole::LedgerEngineering,
        8 => AgentRole::ConsensusEngineering,
        9 => AgentRole::WalletSecurity,
        10 => AgentRole::CryptoAgility,
        11 => AgentRole::AdversarialVerification,
        12 => AgentRole::Assurance,
        _ => return Err(DecodeError),
    })
}

const fn evidence_kind_code(kind: EvidenceKind) -> u8 {
    match kind {
        EvidenceKind::ResearchNote => 1,
        EvidenceKind::TestRun => 2,
        EvidenceKind::AttackReport => 3,
        EvidenceKind::FormalResult => 4,
        EvidenceKind::IndependentReview => 5,
        EvidenceKind::BuildArtifact => 6,
    }
}

const fn evidence_kind_from_code(code: u8) -> Result<EvidenceKind, DecodeError> {
    Ok(match code {
        1 => EvidenceKind::ResearchNote,
        2 => EvidenceKind::TestRun,
        3 => EvidenceKind::AttackReport,
        4 => EvidenceKind::FormalResult,
        5 => EvidenceKind::IndependentReview,
        6 => EvidenceKind::BuildArtifact,
        _ => return Err(DecodeError),
    })
}

const TAG_TASK_CREATED: u8 = 1;
const TAG_STATE_CHANGED: u8 = 2;
const TAG_EVIDENCE_RECORDED: u8 = 3;
const TAG_AGENT_ASSIGNED: u8 = 4;

/// Task a workflow event belongs to.
pub(crate) const fn event_task_id(event: &WorkflowEvent) -> &TaskId {
    match event {
        WorkflowEvent::TaskCreated { task_id, .. }
        | WorkflowEvent::StateChanged { task_id, .. }
        | WorkflowEvent::EvidenceRecorded { task_id, .. }
        | WorkflowEvent::AgentAssigned { task_id, .. } => task_id,
    }
}

fn write_evidence(w: &mut Writer, evidence: &EvidenceRecord) {
    w.str(&evidence.evidence_id);
    w.str(&evidence.task_id.0);
    w.u8(evidence_kind_code(evidence.kind));
    w.str(&evidence.subject);
    w.str(&evidence.artifact_digest);
    w.str(&evidence.producer.0);
    w.u64(evidence.created_at_unix);
}

fn read_evidence(r: &mut Reader<'_>) -> Result<EvidenceRecord, DecodeError> {
    Ok(EvidenceRecord {
        evidence_id: r.str()?,
        task_id: TaskId(r.str()?),
        kind: evidence_kind_from_code(r.u8()?)?,
        subject: r.str()?,
        artifact_digest: r.str()?,
        producer: AgentId(r.str()?),
        created_at_unix: r.u64()?,
    })
}

/// Encode an event envelope as one journal record payload.
pub(crate) fn encode_envelope(envelope: &EventEnvelope) -> Vec<u8> {
    let mut w = Writer::new();
    w.u64(envelope.revision);
    match &envelope.event {
        WorkflowEvent::TaskCreated {
            task_id,
            created_at_unix,
        } => {
            w.u8(TAG_TASK_CREATED);
            w.str(&task_id.0);
            w.u64(*created_at_unix);
        }
        WorkflowEvent::StateChanged {
            task_id,
            from,
            to,
            actor,
            reason,
        } => {
            w.u8(TAG_STATE_CHANGED);
            w.str(&task_id.0);
            w.u8(state_code(*from));
            w.u8(state_code(*to));
            w.str(&actor.0);
            w.str(reason);
        }
        WorkflowEvent::EvidenceRecorded { task_id, evidence } => {
            w.u8(TAG_EVIDENCE_RECORDED);
            w.str(&task_id.0);
            write_evidence(&mut w, evidence);
        }
        WorkflowEvent::AgentAssigned {
            task_id,
            agent_id,
            role,
        } => {
            w.u8(TAG_AGENT_ASSIGNED);
            w.str(&task_id.0);
            w.str(&agent_id.0);
            w.u8(role_code(*role));
        }
    }
    w.finish()
}

/// Decode a journal record payload into an event envelope, rejecting trailing bytes.
pub(crate) fn decode_envelope(payload: &[u8]) -> Result<EventEnvelope, DecodeError> {
    let mut r = Reader::new(payload);
    let revision = r.u64()?;
    let event = match r.u8()? {
        TAG_TASK_CREATED => WorkflowEvent::TaskCreated {
            task_id: TaskId(r.str()?),
            created_at_unix: r.u64()?,
        },
        TAG_STATE_CHANGED => WorkflowEvent::StateChanged {
            task_id: TaskId(r.str()?),
            from: state_from_code(r.u8()?)?,
            to: state_from_code(r.u8()?)?,
            actor: AgentId(r.str()?),
            reason: r.str()?,
        },
        TAG_EVIDENCE_RECORDED => WorkflowEvent::EvidenceRecorded {
            task_id: TaskId(r.str()?),
            evidence: read_evidence(&mut r)?,
        },
        TAG_AGENT_ASSIGNED => WorkflowEvent::AgentAssigned {
            task_id: TaskId(r.str()?),
            agent_id: AgentId(r.str()?),
            role: role_from_code(r.u8()?)?,
        },
        _ => return Err(DecodeError),
    };
    r.finish()?;
    Ok(EventEnvelope { revision, event })
}

/// Encode a consumed-nonce record.
pub(crate) fn encode_nonce(nonce: &str, expires_at_unix: u64) -> Vec<u8> {
    let mut w = Writer::new();
    w.str(nonce);
    w.u64(expires_at_unix);
    w.finish()
}

/// Decode a consumed-nonce record, rejecting trailing bytes.
pub(crate) fn decode_nonce(payload: &[u8]) -> Result<(String, u64), DecodeError> {
    let mut r = Reader::new(payload);
    let nonce = r.str()?;
    let expires_at_unix = r.u64()?;
    r.finish()?;
    Ok((nonce, expires_at_unix))
}

#[cfg(test)]
mod tests {
    use aegis_types::{AgentId, AgentRole, EvidenceKind, EvidenceRecord, TaskId, TaskState};
    use aegis_workflow::{EventEnvelope, WorkflowEvent};

    use super::{DecodeError, decode_envelope, decode_nonce, encode_envelope, encode_nonce};

    fn sample_events() -> Vec<WorkflowEvent> {
        let task_id = TaskId("TR-006-commitment".into());
        vec![
            WorkflowEvent::TaskCreated {
                task_id: task_id.clone(),
                created_at_unix: 1_764_800_000,
            },
            WorkflowEvent::StateChanged {
                task_id: task_id.clone(),
                from: TaskState::Proposed,
                to: TaskState::Ready,
                actor: AgentId("director".into()),
                reason: "dépendances résolues — 依存関係".into(),
            },
            WorkflowEvent::EvidenceRecorded {
                task_id: task_id.clone(),
                evidence: EvidenceRecord {
                    evidence_id: "ev-1".into(),
                    task_id: task_id.clone(),
                    kind: EvidenceKind::AttackReport,
                    subject: "commitment amount recovery".into(),
                    artifact_digest: "sha256:00".into(),
                    producer: AgentId("pqc-1".into()),
                    created_at_unix: 1_764_800_100,
                },
            },
            WorkflowEvent::AgentAssigned {
                task_id,
                agent_id: AgentId("assurance-1".into()),
                role: AgentRole::Assurance,
            },
        ]
    }

    #[test]
    fn every_event_shape_round_trips() {
        for (index, event) in sample_events().into_iter().enumerate() {
            let envelope = EventEnvelope {
                revision: index as u64 + 1,
                event,
            };
            let bytes = encode_envelope(&envelope);
            assert_eq!(decode_envelope(&bytes), Ok(envelope));
        }
    }

    #[test]
    fn every_enum_variant_round_trips() {
        use TaskState::{
            Accepted, AwaitingReview, Blocked, Cancelled, Proposed, Ready, Rejected, Running,
        };
        let task_id = TaskId("t".into());
        for state in [
            Proposed,
            Ready,
            Running,
            AwaitingReview,
            Blocked,
            Accepted,
            Rejected,
            Cancelled,
        ] {
            let envelope = EventEnvelope {
                revision: 1,
                event: WorkflowEvent::StateChanged {
                    task_id: task_id.clone(),
                    from: state,
                    to: state,
                    actor: AgentId("a".into()),
                    reason: String::new(),
                },
            };
            assert_eq!(decode_envelope(&encode_envelope(&envelope)), Ok(envelope));
        }
        for role in [
            AgentRole::CryptographyResearch,
            AgentRole::PqcCryptanalysis,
            AgentRole::ZeroKnowledge,
            AgentRole::ProtocolArchitecture,
            AgentRole::RustEngineering,
            AgentRole::FormalVerification,
            AgentRole::LedgerEngineering,
            AgentRole::ConsensusEngineering,
            AgentRole::WalletSecurity,
            AgentRole::CryptoAgility,
            AgentRole::AdversarialVerification,
            AgentRole::Assurance,
        ] {
            let envelope = EventEnvelope {
                revision: 1,
                event: WorkflowEvent::AgentAssigned {
                    task_id: task_id.clone(),
                    agent_id: AgentId("a".into()),
                    role,
                },
            };
            assert_eq!(decode_envelope(&encode_envelope(&envelope)), Ok(envelope));
        }
        for kind in [
            EvidenceKind::ResearchNote,
            EvidenceKind::TestRun,
            EvidenceKind::AttackReport,
            EvidenceKind::FormalResult,
            EvidenceKind::IndependentReview,
            EvidenceKind::BuildArtifact,
        ] {
            let envelope = EventEnvelope {
                revision: 1,
                event: WorkflowEvent::EvidenceRecorded {
                    task_id: task_id.clone(),
                    evidence: EvidenceRecord {
                        evidence_id: "e".into(),
                        task_id: task_id.clone(),
                        kind,
                        subject: "s".into(),
                        artifact_digest: "d".into(),
                        producer: AgentId("p".into()),
                        created_at_unix: 0,
                    },
                },
            };
            assert_eq!(decode_envelope(&encode_envelope(&envelope)), Ok(envelope));
        }
    }

    #[test]
    fn truncation_at_every_length_is_rejected() {
        for event in sample_events() {
            let bytes = encode_envelope(&EventEnvelope { revision: 1, event });
            for cut in 0..bytes.len() {
                assert_eq!(
                    decode_envelope(&bytes[..cut]),
                    Err(DecodeError),
                    "cut {cut}"
                );
            }
        }
    }

    #[test]
    fn trailing_bytes_unknown_tags_and_bad_codes_are_rejected() {
        let event = sample_events().remove(0);
        let mut bytes = encode_envelope(&EventEnvelope { revision: 1, event });
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert_eq!(decode_envelope(&trailing), Err(DecodeError));

        bytes[8] = 99; // tag byte follows the 8-byte revision
        assert_eq!(decode_envelope(&bytes), Err(DecodeError));

        let state_event = sample_events().remove(1);
        let mut state_bytes = encode_envelope(&EventEnvelope {
            revision: 2,
            event: state_event,
        });
        let from_offset = 8 + 1 + 4 + "TR-006-commitment".len();
        state_bytes[from_offset] = 0;
        assert_eq!(decode_envelope(&state_bytes), Err(DecodeError));
    }

    #[test]
    fn hostile_string_length_cannot_overallocate() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&1_u64.to_le_bytes());
        bytes.push(1); // TaskCreated
        bytes.extend_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(decode_envelope(&bytes), Err(DecodeError));
    }

    #[test]
    fn invalid_utf8_is_rejected() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&1_u64.to_le_bytes());
        bytes.push(1);
        bytes.extend_from_slice(&2_u32.to_le_bytes());
        bytes.extend_from_slice(&[0xff, 0xfe]);
        bytes.extend_from_slice(&0_u64.to_le_bytes());
        assert_eq!(decode_envelope(&bytes), Err(DecodeError));
    }

    #[test]
    fn nonce_record_round_trips_and_rejects_garbage() {
        let bytes = encode_nonce("nonce-1", 42);
        assert_eq!(decode_nonce(&bytes), Ok(("nonce-1".to_owned(), 42)));
        assert_eq!(decode_nonce(&bytes[..bytes.len() - 1]), Err(DecodeError));
        let mut extra = bytes;
        extra.push(0);
        assert_eq!(decode_nonce(&extra), Err(DecodeError));
    }
}
