//! Journal error types.

use std::fmt;
use std::io;

/// Why a journal record or file region failed verification.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CorruptionKind {
    /// The stored hash does not match the hash recomputed from the chain.
    HashMismatch,
    /// A frame declares a zero or oversized payload length.
    InvalidLength,
    /// The payload passed the hash check but is not a valid record encoding.
    InvalidPayload,
    /// A revision is not the successor of the previous revision in its stream.
    RevisionGap,
    /// A nonce was recorded as consumed more than once.
    DuplicateNonce,
}

impl fmt::Display for CorruptionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::HashMismatch => "hash chain mismatch",
            Self::InvalidLength => "invalid frame length",
            Self::InvalidPayload => "invalid record payload",
            Self::RevisionGap => "revision gap or reordering",
            Self::DuplicateNonce => "nonce consumed twice",
        })
    }
}

/// Failure while opening, verifying or appending to a journal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JournalError {
    /// An operating-system I/O operation failed.
    Io {
        /// Operation that failed.
        context: &'static str,
        /// I/O error category.
        kind: io::ErrorKind,
    },
    /// The file header is not an AEGIS journal header for the requested stream.
    BadHeader,
    /// Another process or handle holds the exclusive writer lock.
    Locked,
    /// The journal content failed verification. It is never repaired automatically.
    Corrupt {
        /// Zero-based index of the first record that failed verification.
        record_index: u64,
        /// Failure category.
        kind: CorruptionKind,
    },
    /// The payload exceeds [`crate::MAX_PAYLOAD_LEN`] or is empty.
    InvalidPayloadSize,
    /// A previous write or sync failed; the on-disk state is unknown, so the handle refuses writes.
    Poisoned,
}

impl JournalError {
    pub(crate) fn io(context: &'static str, error: &io::Error) -> Self {
        Self::Io {
            context,
            kind: error.kind(),
        }
    }
}

impl fmt::Display for JournalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { context, kind } => write!(f, "journal I/O failure during {context}: {kind}"),
            Self::BadHeader => f.write_str("file is not a journal for the requested stream"),
            Self::Locked => f.write_str("journal is locked by another writer"),
            Self::Corrupt { record_index, kind } => {
                write!(f, "journal corrupt at record {record_index}: {kind}")
            }
            Self::InvalidPayloadSize => f.write_str("record payload is empty or too large"),
            Self::Poisoned => f.write_str("journal handle poisoned by an earlier write failure"),
        }
    }
}

impl std::error::Error for JournalError {}
