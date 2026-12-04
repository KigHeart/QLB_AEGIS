//! Hash-chained frame format and verification scan.
//!
//! File layout: `header (16 bytes) || frame*`, where
//! `header = MAGIC (8) || stream label (8)` and each frame is
//! `payload_len: u32 LE || payload || link: [u8; 32]` with
//! `link = SHA-256(previous_link || payload_len: u32 LE || payload)`.
//! The first `previous_link` is derived from the header, binding the chain to its stream.
//!
//! The chain makes edits, deletions and reordering of *earlier* records detectable by
//! anyone holding a trusted copy of a later head hash. It does not authenticate the
//! writer: an attacker with write access can rebuild a consistent chain unless the head
//! hash is anchored elsewhere.

use sha2::{Digest as _, Sha256};

use crate::error::{CorruptionKind, JournalError};

/// Largest accepted record payload, in bytes.
pub const MAX_PAYLOAD_LEN: usize = 1 << 20;

pub(crate) const HASH_LEN: usize = 32;
pub(crate) const HEADER_LEN: usize = 16;
const LEN_PREFIX: usize = 4;
const MAGIC: [u8; 8] = *b"AEGISJ01";
const GENESIS_DOMAIN: &[u8] = b"aegis-journal-genesis-v1";

/// SHA-256 chain link.
pub type Link = [u8; HASH_LEN];

/// Independent journal stream; the stream is bound into the file header and chain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JournalStream {
    /// Workflow event journal.
    Events,
    /// Consumed permit nonces.
    Nonces,
}

impl JournalStream {
    const fn label(self) -> [u8; 8] {
        match self {
            Self::Events => *b"events\0\0",
            Self::Nonces => *b"nonces\0\0",
        }
    }
}

pub(crate) fn header(stream: JournalStream) -> [u8; HEADER_LEN] {
    let mut out = [0_u8; HEADER_LEN];
    out[..8].copy_from_slice(&MAGIC);
    out[8..].copy_from_slice(&stream.label());
    out
}

pub(crate) fn genesis(stream: JournalStream) -> Link {
    let mut hasher = Sha256::new();
    hasher.update(GENESIS_DOMAIN);
    hasher.update(header(stream));
    hasher.finalize().into()
}

fn link(previous: &Link, payload: &[u8]) -> Link {
    let mut hasher = Sha256::new();
    hasher.update(previous);
    hasher.update(payload_len_bytes(payload));
    hasher.update(payload);
    hasher.finalize().into()
}

fn payload_len_bytes(payload: &[u8]) -> [u8; LEN_PREFIX] {
    // Callers bound `payload.len()` by MAX_PAYLOAD_LEN, which fits in u32.
    u32::try_from(payload.len())
        .unwrap_or(u32::MAX)
        .to_le_bytes()
}

/// Encode one frame chained after `previous`; returns the bytes and the new head.
pub(crate) fn encode(previous: &Link, payload: &[u8]) -> Result<(Vec<u8>, Link), JournalError> {
    if payload.is_empty() || payload.len() > MAX_PAYLOAD_LEN {
        return Err(JournalError::InvalidPayloadSize);
    }
    let head = link(previous, payload);
    let mut bytes = Vec::with_capacity(LEN_PREFIX + payload.len() + HASH_LEN);
    bytes.extend_from_slice(&payload_len_bytes(payload));
    bytes.extend_from_slice(payload);
    bytes.extend_from_slice(&head);
    Ok((bytes, head))
}

/// Result of scanning a journal file's bytes.
#[derive(Debug)]
pub(crate) struct Scan {
    /// Verified payloads in order.
    pub(crate) payloads: Vec<Vec<u8>>,
    /// Chain head after the last verified record.
    pub(crate) head: Link,
    /// Length of the verified prefix (header plus complete, valid frames).
    pub(crate) valid_len: u64,
    /// Bytes after the verified prefix that form an incomplete final write.
    pub(crate) torn_bytes: u64,
}

/// Verify `bytes` as a journal for `stream`.
///
/// An incomplete final frame (a crash during append) is reported as `torn_bytes`.
/// A complete frame that fails verification is [`JournalError::Corrupt`]; it is never
/// treated as a torn write.
pub(crate) fn scan(bytes: &[u8], stream: JournalStream) -> Result<Scan, JournalError> {
    let expected_header = header(stream);
    let genesis = genesis(stream);

    if bytes.len() < HEADER_LEN {
        // A crash while creating the file can leave a strict prefix of the header.
        return if expected_header.starts_with(bytes) {
            Ok(Scan {
                payloads: Vec::new(),
                head: genesis,
                valid_len: 0,
                torn_bytes: bytes.len() as u64,
            })
        } else {
            Err(JournalError::BadHeader)
        };
    }
    if bytes[..HEADER_LEN] != expected_header {
        return Err(JournalError::BadHeader);
    }

    let mut payloads = Vec::new();
    let mut head = genesis;
    let mut offset = HEADER_LEN;

    loop {
        let remaining = &bytes[offset..];
        if remaining.is_empty() {
            break;
        }
        let record_index = payloads.len() as u64;
        if remaining.len() < LEN_PREFIX {
            return Ok(torn(payloads, head, offset, bytes.len()));
        }
        let declared = u32::from_le_bytes([remaining[0], remaining[1], remaining[2], remaining[3]]);
        let payload_len = usize::try_from(declared).unwrap_or(usize::MAX);
        if payload_len == 0 || payload_len > MAX_PAYLOAD_LEN {
            return Err(JournalError::Corrupt {
                record_index,
                kind: CorruptionKind::InvalidLength,
            });
        }
        let frame_len = LEN_PREFIX + payload_len + HASH_LEN;
        if remaining.len() < frame_len {
            return Ok(torn(payloads, head, offset, bytes.len()));
        }
        let payload = &remaining[LEN_PREFIX..LEN_PREFIX + payload_len];
        let stored = &remaining[LEN_PREFIX + payload_len..frame_len];
        let computed = link(&head, payload);
        if stored != computed {
            return Err(JournalError::Corrupt {
                record_index,
                kind: CorruptionKind::HashMismatch,
            });
        }
        payloads.push(payload.to_vec());
        head = computed;
        offset += frame_len;
    }

    Ok(Scan {
        payloads,
        head,
        valid_len: offset as u64,
        torn_bytes: 0,
    })
}

fn torn(payloads: Vec<Vec<u8>>, head: Link, valid: usize, total: usize) -> Scan {
    Scan {
        payloads,
        head,
        valid_len: valid as u64,
        torn_bytes: (total - valid) as u64,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CorruptionKind, HEADER_LEN, JournalError, JournalStream, MAX_PAYLOAD_LEN, encode, genesis,
        header, scan,
    };

    fn build(payloads: &[&[u8]]) -> Vec<u8> {
        let mut bytes = header(JournalStream::Events).to_vec();
        let mut head = genesis(JournalStream::Events);
        for payload in payloads {
            let (frame, next) = encode(&head, payload).expect("encode");
            bytes.extend_from_slice(&frame);
            head = next;
        }
        bytes
    }

    #[test]
    fn scan_returns_payloads_and_head() {
        let bytes = build(&[b"one", b"two", b"three"]);
        let scan = scan(&bytes, JournalStream::Events).expect("scan");
        assert_eq!(
            scan.payloads,
            vec![b"one".to_vec(), b"two".to_vec(), b"three".to_vec()]
        );
        assert_eq!(scan.valid_len, bytes.len() as u64);
        assert_eq!(scan.torn_bytes, 0);
    }

    #[test]
    fn incomplete_final_frame_is_torn_not_corrupt() {
        let full = build(&[b"one", b"two"]);
        let prefix_len = build(&[b"one"]).len();
        for cut in prefix_len + 1..full.len() {
            let scan = scan(&full[..cut], JournalStream::Events).expect("torn tail is recoverable");
            assert_eq!(scan.payloads.len(), 1, "cut at {cut}");
            assert_eq!(scan.valid_len, prefix_len as u64);
            assert_eq!(scan.torn_bytes, (cut - prefix_len) as u64);
        }
    }

    #[test]
    fn partial_header_is_torn_creation() {
        let header = header(JournalStream::Events);
        for cut in 0..HEADER_LEN {
            let scan = scan(&header[..cut], JournalStream::Events).expect("prefix of header");
            assert!(scan.payloads.is_empty());
            assert_eq!(scan.valid_len, 0);
        }
    }

    #[test]
    fn flipped_bit_in_any_complete_frame_is_corrupt() {
        let bytes = build(&[b"one", b"two", b"three"]);
        for index in HEADER_LEN..bytes.len() {
            let mut tampered = bytes.clone();
            tampered[index] ^= 0x01;
            let result = scan(&tampered, JournalStream::Events);
            // A flip in a length prefix may make the frame look incomplete (torn); that case
            // must still never return all three original payloads.
            match result {
                Err(JournalError::Corrupt { .. }) => {}
                Ok(scan) => assert!(scan.payloads.len() < 3, "flip at {index} went unnoticed"),
                Err(other) => panic!("unexpected error at {index}: {other}"),
            }
        }
    }

    #[test]
    fn reordered_frames_are_detected() {
        let first = build(&[b"one"]);
        let both = build(&[b"one", b"two"]);
        let second_frame = &both[first.len()..];
        let mut tampered = header(JournalStream::Events).to_vec();
        tampered.extend_from_slice(second_frame);
        assert!(matches!(
            scan(&tampered, JournalStream::Events),
            Err(JournalError::Corrupt {
                record_index: 0,
                kind: CorruptionKind::HashMismatch
            })
        ));
    }

    #[test]
    fn stream_is_bound_into_header() {
        let bytes = build(&[b"one"]);
        assert_eq!(
            scan(&bytes, JournalStream::Nonces).unwrap_err(),
            JournalError::BadHeader
        );
    }

    #[test]
    fn zero_length_frame_is_corrupt() {
        let mut bytes = header(JournalStream::Events).to_vec();
        bytes.extend_from_slice(&[0; 40]);
        assert!(matches!(
            scan(&bytes, JournalStream::Events),
            Err(JournalError::Corrupt {
                kind: CorruptionKind::InvalidLength,
                ..
            })
        ));
    }

    #[test]
    fn encode_rejects_empty_and_oversized_payloads() {
        let head = genesis(JournalStream::Events);
        assert_eq!(
            encode(&head, b"").unwrap_err(),
            JournalError::InvalidPayloadSize
        );
        let big = vec![0_u8; MAX_PAYLOAD_LEN + 1];
        assert_eq!(
            encode(&head, &big).unwrap_err(),
            JournalError::InvalidPayloadSize
        );
        assert!(encode(&head, &big[..MAX_PAYLOAD_LEN]).is_ok());
    }
}
