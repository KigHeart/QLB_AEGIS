//! Durable [`NonceStore`] that makes permit replay prevention survive restarts.

use std::collections::HashMap;
use std::path::Path;

use aegis_kernel::{NonceStore, NonceStoreError};

use crate::codec::{decode_nonce, encode_nonce};
use crate::error::{CorruptionKind, JournalError};
use crate::frame::{JournalStream, Link};
use crate::log::{HashChainLog, Recovery};

/// Consumed-nonce store persisting each nonce before reporting it consumed.
///
/// A nonce is recorded durably *before* [`NonceStore::consume_once`] returns `Ok`, so a
/// crash can at worst burn a nonce, never allow its reuse. Records are retained for the
/// life of the file; expired nonces are not compacted away.
#[derive(Debug)]
pub struct DurableNonceStore {
    log: HashChainLog,
    consumed: HashMap<String, u64>,
}

impl DurableNonceStore {
    /// Open or create the nonce journal at `path`, verifying its chain and rejecting duplicates.
    pub fn open(path: &Path) -> Result<(Self, Recovery), JournalError> {
        let (log, payloads, recovery) = HashChainLog::open(path, JournalStream::Nonces)?;
        let mut consumed = HashMap::with_capacity(payloads.len());
        for (index, payload) in payloads.iter().enumerate() {
            let record_index = index as u64;
            let (nonce, expires_at_unix) =
                decode_nonce(payload).map_err(|_| JournalError::Corrupt {
                    record_index,
                    kind: CorruptionKind::InvalidPayload,
                })?;
            if nonce.is_empty() {
                return Err(JournalError::Corrupt {
                    record_index,
                    kind: CorruptionKind::InvalidPayload,
                });
            }
            if consumed.insert(nonce, expires_at_unix).is_some() {
                return Err(JournalError::Corrupt {
                    record_index,
                    kind: CorruptionKind::DuplicateNonce,
                });
            }
        }
        Ok((Self { log, consumed }, recovery))
    }

    /// Verify a nonce journal file without locking or modifying it.
    pub fn verify(path: &Path) -> Result<crate::VerifyReport, JournalError> {
        HashChainLog::verify(path, JournalStream::Nonces)
    }

    /// Whether `nonce` has been consumed.
    #[must_use]
    pub fn is_consumed(&self, nonce: &str) -> bool {
        self.consumed.contains_key(nonce)
    }

    /// Number of consumed nonces.
    #[must_use]
    pub fn consumed_count(&self) -> usize {
        self.consumed.len()
    }

    /// Chain head after the last nonce; anchor it outside this file to detect rewrites.
    #[must_use]
    pub const fn head(&self) -> Link {
        self.log.head()
    }
}

impl NonceStore for DurableNonceStore {
    /// Consume `nonce` exactly once. An empty or already-consumed nonce, or any storage
    /// failure, is an error: the permit must then be treated as unusable.
    fn consume_once(&mut self, nonce: &str, expires_at_unix: u64) -> Result<(), NonceStoreError> {
        if nonce.is_empty() || self.consumed.contains_key(nonce) {
            return Err(NonceStoreError);
        }
        self.log
            .append(&encode_nonce(nonce, expires_at_unix))
            .map_err(|_| NonceStoreError)?;
        self.consumed.insert(nonce.to_owned(), expires_at_unix);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use aegis_kernel::{
        ActionContext, AuthorityKernel, AuthorizationError, NonceStore, NonceStoreError,
        PermitVerifier,
    };
    use aegis_types::{AgentId, Capability, PermitId, TaskId, WorkPermit};

    use super::DurableNonceStore;
    use crate::error::{CorruptionKind, JournalError};
    use crate::frame::JournalStream;
    use crate::log::HashChainLog;
    use crate::test_support::TempDir;

    /// Test double: signature checking is out of scope for the journal.
    struct AcceptAllSignatures;

    impl PermitVerifier for AcceptAllSignatures {
        fn verify(&self, _permit: &WorkPermit) -> bool {
            true
        }
    }

    fn permit(nonce: &str) -> WorkPermit {
        WorkPermit {
            permit_id: PermitId("p-1".into()),
            agent_id: AgentId("agent".into()),
            task_id: TaskId("task".into()),
            repository: "qalabash".into(),
            branch: "research/tr-006".into(),
            capabilities: vec![Capability::ReadRepository],
            expires_at_unix: 2_000,
            nonce: nonce.into(),
            signature: vec![1],
        }
    }

    #[test]
    fn nonce_is_consumed_once_and_stays_consumed_after_reopen() {
        let dir = TempDir::new();
        let path = dir.file("nonces.journal");
        {
            let (mut store, _) = DurableNonceStore::open(&path).expect("open");
            assert!(store.consume_once("n-1", 500).is_ok());
            assert_eq!(store.consume_once("n-1", 500), Err(NonceStoreError));
            assert!(store.consume_once("n-2", 600).is_ok());
            assert_eq!(store.consumed_count(), 2);
        }
        let (mut store, recovery) = DurableNonceStore::open(&path).expect("reopen");
        assert_eq!(recovery.records, 2);
        assert!(store.is_consumed("n-1"));
        assert_eq!(store.consume_once("n-1", 500), Err(NonceStoreError));
        assert_eq!(store.consume_once("n-2", 600), Err(NonceStoreError));
        assert!(store.consume_once("n-3", 700).is_ok());
    }

    #[test]
    fn empty_nonce_is_refused_and_not_recorded() {
        let dir = TempDir::new();
        let (mut store, _) = DurableNonceStore::open(&dir.file("nonces.journal")).expect("open");
        assert_eq!(store.consume_once("", 1), Err(NonceStoreError));
        assert_eq!(store.consumed_count(), 0);
    }

    #[test]
    fn nonce_that_cannot_be_persisted_is_not_consumed() {
        let dir = TempDir::new();
        let (mut store, _) = DurableNonceStore::open(&dir.file("nonces.journal")).expect("open");
        let oversized = "x".repeat(crate::MAX_PAYLOAD_LEN);
        assert_eq!(store.consume_once(&oversized, 1), Err(NonceStoreError));
        assert!(!store.is_consumed(&oversized));
        assert!(store.consume_once("ok", 1).is_ok());
    }

    #[test]
    fn duplicate_nonce_records_make_the_journal_corrupt() {
        use crate::codec::encode_nonce;
        let dir = TempDir::new();
        let path = dir.file("nonces.journal");
        {
            let (mut log, ..) = HashChainLog::open(&path, JournalStream::Nonces).expect("open");
            log.append(&encode_nonce("n-1", 5)).expect("append");
            log.append(&encode_nonce("n-1", 5)).expect("append");
        }
        assert_eq!(
            DurableNonceStore::open(&path).unwrap_err(),
            JournalError::Corrupt {
                record_index: 1,
                kind: CorruptionKind::DuplicateNonce
            }
        );
    }

    #[test]
    fn event_journal_cannot_be_opened_as_nonce_journal() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        drop(crate::DurableEventStore::open(&path).expect("open events"));
        assert_eq!(
            DurableNonceStore::open(&path).unwrap_err(),
            JournalError::BadHeader
        );
    }

    #[test]
    fn authority_kernel_rejects_permit_replay_across_a_restart() {
        let dir = TempDir::new();
        let path = dir.file("nonces.journal");
        let agent = AgentId("agent".into());
        let task = TaskId("task".into());
        let action = ActionContext {
            agent_id: &agent,
            task_id: &task,
            repository: "qalabash",
            branch: "research/tr-006",
            capability: Capability::ReadRepository,
            now_unix: 1_000,
        };
        let permit = permit("permit-nonce");
        {
            let (nonces, _) = DurableNonceStore::open(&path).expect("open");
            let mut kernel = AuthorityKernel::new(AcceptAllSignatures, nonces);
            assert_eq!(kernel.authorize(&permit, &action), Ok(()));
            assert_eq!(
                kernel.authorize(&permit, &action),
                Err(AuthorizationError::ReplayOrJournalFailure)
            );
        }
        let (nonces, _) = DurableNonceStore::open(&path).expect("reopen");
        let mut restarted = AuthorityKernel::new(AcceptAllSignatures, nonces);
        assert_eq!(
            restarted.authorize(&permit, &action),
            Err(AuthorizationError::ReplayOrJournalFailure)
        );
    }
}
