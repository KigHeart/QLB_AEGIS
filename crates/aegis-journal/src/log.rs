//! Single-writer, fsync-per-append file log over the hash-chained frame format.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use crate::error::JournalError;
use crate::frame::{self, JournalStream, Link};

/// What opening a journal found and did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Recovery {
    /// Number of verified records loaded.
    pub records: u64,
    /// Bytes of an incomplete final write that were removed. Always smaller than one frame.
    pub truncated_bytes: u64,
    /// Whether the file was created (or its header rewritten after a torn creation).
    pub initialised: bool,
}

/// Read-only verification result for a journal file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VerifyReport {
    /// Number of verified records.
    pub records: u64,
    /// Chain head after the last verified record; anchor this value elsewhere to detect rewrites.
    pub head: Link,
    /// Bytes of an incomplete trailing write that opening the journal would remove.
    pub torn_bytes: u64,
}

/// Open journal with an exclusive writer lock.
///
/// Durability: every successful [`HashChainLog::append`] has been written and `fdatasync`ed.
/// After any failure whose effect on disk is unknown, the handle is poisoned and refuses
/// further writes; reopen the journal to re-verify what is actually stored.
#[derive(Debug)]
pub struct HashChainLog {
    file: File,
    head: Link,
    end: u64,
    records: u64,
    poisoned: bool,
}

impl HashChainLog {
    /// Open or create the journal at `path`, verify it, repair a torn tail and take the writer lock.
    ///
    /// Returns the verified payloads in order. Corruption other than an incomplete final
    /// write is reported as an error and never repaired automatically.
    pub fn open(
        path: &Path,
        stream: JournalStream,
    ) -> Result<(Self, Vec<Vec<u8>>, Recovery), JournalError> {
        let existed = path.exists();
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(|e| JournalError::io("open", &e))?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(JournalError::Locked),
            Err(TryLockError::Error(e)) => return Err(JournalError::io("lock", &e)),
        }

        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)
            .map_err(|e| JournalError::io("read", &e))?;
        let scan = frame::scan(&bytes, stream)?;

        let mut initialised = false;
        let mut truncated_bytes = 0;
        if scan.valid_len == 0 {
            // New file, or a crash during creation left a partial header: write a fresh header.
            file.set_len(0)
                .map_err(|e| JournalError::io("truncate", &e))?;
            file.seek(SeekFrom::Start(0))
                .map_err(|e| JournalError::io("seek", &e))?;
            file.write_all(&frame::header(stream))
                .map_err(|e| JournalError::io("write header", &e))?;
            file.sync_all()
                .map_err(|e| JournalError::io("sync header", &e))?;
            if !existed || scan.torn_bytes > 0 {
                sync_parent(path)?;
            }
            initialised = true;
        } else if scan.torn_bytes > 0 {
            file.set_len(scan.valid_len)
                .map_err(|e| JournalError::io("truncate torn tail", &e))?;
            file.sync_all()
                .map_err(|e| JournalError::io("sync truncation", &e))?;
            truncated_bytes = scan.torn_bytes;
        }
        let end = if scan.valid_len == 0 {
            frame::HEADER_LEN as u64
        } else {
            scan.valid_len
        };
        file.seek(SeekFrom::Start(end))
            .map_err(|e| JournalError::io("seek", &e))?;

        let records = scan.payloads.len() as u64;
        let recovery = Recovery {
            records,
            truncated_bytes,
            initialised,
        };
        let log = Self {
            file,
            head: scan.head,
            end,
            records,
            poisoned: false,
        };
        Ok((log, scan.payloads, recovery))
    }

    /// Verify a journal file without locking, repairing or modifying it.
    pub fn verify(path: &Path, stream: JournalStream) -> Result<VerifyReport, JournalError> {
        let bytes = std::fs::read(path).map_err(|e| JournalError::io("read", &e))?;
        let scan = frame::scan(&bytes, stream)?;
        Ok(VerifyReport {
            records: scan.payloads.len() as u64,
            head: scan.head,
            torn_bytes: scan.torn_bytes,
        })
    }

    /// Append one record and make it durable before returning.
    pub fn append(&mut self, payload: &[u8]) -> Result<(), JournalError> {
        if self.poisoned {
            return Err(JournalError::Poisoned);
        }
        let (bytes, head) = frame::encode(&self.head, payload)?;

        if let Err(e) = self.file.write_all(&bytes) {
            // Partial bytes may be on disk. Restore the verified length; if that fails too,
            // the file state is unknown.
            if self.rollback().is_err() {
                self.poisoned = true;
            }
            return Err(JournalError::io("write", &e));
        }
        if let Err(e) = self.file.sync_data() {
            // After a failed fsync the kernel may have dropped dirty pages: durability is unknown.
            self.poisoned = true;
            return Err(JournalError::io("sync", &e));
        }
        self.head = head;
        self.end += bytes.len() as u64;
        self.records += 1;
        Ok(())
    }

    /// Chain head after the last record.
    #[must_use]
    pub const fn head(&self) -> Link {
        self.head
    }

    /// Number of records in the journal.
    #[must_use]
    pub const fn records(&self) -> u64 {
        self.records
    }

    /// Whether an earlier failure has made this handle refuse writes.
    #[must_use]
    pub const fn is_poisoned(&self) -> bool {
        self.poisoned
    }

    fn rollback(&mut self) -> std::io::Result<()> {
        self.file.set_len(self.end)?;
        self.file.seek(SeekFrom::Start(self.end))?;
        Ok(())
    }
}

#[cfg(unix)]
fn sync_parent(path: &Path) -> Result<(), JournalError> {
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    File::open(parent)
        .and_then(|dir| dir.sync_all())
        .map_err(|e| JournalError::io("sync directory", &e))
}

#[cfg(not(unix))]
fn sync_parent(_path: &Path) -> Result<(), JournalError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs::{self, OpenOptions};
    use std::io::Write;

    use super::{HashChainLog, JournalStream};
    use crate::error::{CorruptionKind, JournalError};
    use crate::test_support::TempDir;

    #[test]
    fn records_survive_reopen_in_order() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        let head = {
            let (mut log, payloads, recovery) =
                HashChainLog::open(&path, JournalStream::Events).expect("open");
            assert!(payloads.is_empty());
            assert!(recovery.initialised);
            log.append(b"alpha").expect("append");
            log.append(b"beta").expect("append");
            assert_eq!(log.records(), 2);
            log.head()
        };
        let (log, payloads, recovery) =
            HashChainLog::open(&path, JournalStream::Events).expect("reopen");
        assert_eq!(payloads, vec![b"alpha".to_vec(), b"beta".to_vec()]);
        assert_eq!(recovery.records, 2);
        assert_eq!(recovery.truncated_bytes, 0);
        assert!(!recovery.initialised);
        assert_eq!(log.head(), head);
    }

    #[test]
    fn torn_tail_is_truncated_and_appends_continue() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        {
            let (mut log, ..) = HashChainLog::open(&path, JournalStream::Events).expect("open");
            log.append(b"alpha").expect("append");
        }
        // Simulate a crash mid-append: a length prefix and part of a payload.
        let mut raw = OpenOptions::new().append(true).open(&path).expect("raw");
        raw.write_all(&[9, 0, 0, 0, b'p', b'a', b'r'])
            .expect("write");
        drop(raw);

        let (mut log, payloads, recovery) =
            HashChainLog::open(&path, JournalStream::Events).expect("recover");
        assert_eq!(payloads, vec![b"alpha".to_vec()]);
        assert_eq!(recovery.truncated_bytes, 7);
        log.append(b"gamma").expect("append after recovery");
        drop(log);

        let (_, payloads, recovery) =
            HashChainLog::open(&path, JournalStream::Events).expect("reopen");
        assert_eq!(payloads, vec![b"alpha".to_vec(), b"gamma".to_vec()]);
        assert_eq!(recovery.truncated_bytes, 0);
    }

    #[test]
    fn tampered_record_is_rejected_and_file_left_untouched() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        {
            let (mut log, ..) = HashChainLog::open(&path, JournalStream::Events).expect("open");
            log.append(b"alpha").expect("append");
            log.append(b"beta").expect("append");
        }
        let mut bytes = fs::read(&path).expect("read");
        bytes[17 + 4] ^= 0xff; // first payload byte of record 0
        fs::write(&path, &bytes).expect("write");

        let error = HashChainLog::open(&path, JournalStream::Events).unwrap_err();
        assert_eq!(
            error,
            JournalError::Corrupt {
                record_index: 0,
                kind: CorruptionKind::HashMismatch
            }
        );
        assert_eq!(
            fs::read(&path).expect("read"),
            bytes,
            "must not repair corruption"
        );
    }

    #[test]
    fn creation_crash_with_partial_header_is_reinitialised() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        fs::write(&path, b"AEGIS").expect("write");
        let (mut log, payloads, recovery) =
            HashChainLog::open(&path, JournalStream::Events).expect("open");
        assert!(payloads.is_empty());
        assert!(recovery.initialised);
        log.append(b"alpha").expect("append");
    }

    #[test]
    fn file_for_other_stream_is_rejected() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        drop(HashChainLog::open(&path, JournalStream::Events).expect("open"));
        assert_eq!(
            HashChainLog::open(&path, JournalStream::Nonces).unwrap_err(),
            JournalError::BadHeader
        );
    }

    #[test]
    fn foreign_file_is_rejected_without_modification() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        fs::write(&path, b"this is definitely not a journal file").expect("write");
        assert_eq!(
            HashChainLog::open(&path, JournalStream::Events).unwrap_err(),
            JournalError::BadHeader
        );
        assert_eq!(
            fs::read(&path).expect("read"),
            b"this is definitely not a journal file"
        );
    }

    #[test]
    fn second_writer_is_locked_out_until_first_closes() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        let (first, ..) = HashChainLog::open(&path, JournalStream::Events).expect("open");
        assert_eq!(
            HashChainLog::open(&path, JournalStream::Events).unwrap_err(),
            JournalError::Locked
        );
        drop(first);
        assert!(HashChainLog::open(&path, JournalStream::Events).is_ok());
    }

    #[test]
    fn verify_is_read_only_and_reports_head_and_torn_bytes() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        let head = {
            let (mut log, ..) = HashChainLog::open(&path, JournalStream::Events).expect("open");
            log.append(b"alpha").expect("append");
            log.head()
        };
        let mut raw = OpenOptions::new().append(true).open(&path).expect("raw");
        raw.write_all(&[3, 0]).expect("write");
        drop(raw);
        let before = fs::read(&path).expect("read");

        let report = HashChainLog::verify(&path, JournalStream::Events).expect("verify");
        assert_eq!(report.records, 1);
        assert_eq!(report.head, head);
        assert_eq!(report.torn_bytes, 2);
        assert_eq!(fs::read(&path).expect("read"), before);
    }

    #[test]
    fn invalid_payload_does_not_poison_or_change_the_log() {
        let dir = TempDir::new();
        let path = dir.file("events.journal");
        let (mut log, ..) = HashChainLog::open(&path, JournalStream::Events).expect("open");
        let head = log.head();
        assert_eq!(
            log.append(b"").unwrap_err(),
            JournalError::InvalidPayloadSize
        );
        assert!(!log.is_poisoned());
        assert_eq!(log.head(), head);
        assert_eq!(log.records(), 0);
        log.append(b"alpha").expect("still writable");
    }
}
