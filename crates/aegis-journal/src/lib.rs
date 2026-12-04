//! Durable, tamper-evident journals for the AEGIS workflow and authority layers.
//!
//! This crate provides:
//!
//! - [`DurableEventStore`], an implementation of [`aegis_workflow::EventStore`] with atomic
//!   compare-and-append semantics, so workflow state survives crashes and restarts.
//! - [`DurableNonceStore`], an implementation of [`aegis_kernel::NonceStore`], so a permit
//!   nonce stays consumed across restarts.
//! - [`HashChainLog`], the shared single-writer, fsync-per-append file log, and
//!   [`HashChainLog::verify`] for read-only integrity checks.
//!
//! # Guarantees
//!
//! - **Durability:** an append is acknowledged only after `fdatasync` succeeds. A failed write
//!   is rolled back; a failed sync poisons the handle, which then refuses writes until the
//!   journal is reopened and re-verified.
//! - **Crash recovery:** an incomplete final frame is removed on open (always less than one
//!   frame of data). Anything else that fails verification is reported as
//!   [`JournalError::Corrupt`] and left untouched for an operator to examine.
//! - **Single writer:** an exclusive advisory file lock prevents two handles writing one file.
//! - **Tamper evidence:** records are SHA-256 hash-chained, with the stream bound into the
//!   genesis link. Editing, dropping or reordering earlier records is detectable.
//!
//! # Limits
//!
//! - The chain is **not authenticated**: someone who can rewrite the file can rebuild a
//!   consistent chain. Anchor [`DurableEventStore::head`] / [`HashChainLog::head`] in a
//!   separate trusted location (signed checkpoint, other host) to detect that.
//! - The advisory lock protects against cooperating processes only, not hostile ones.
//! - This is a single-node file journal: no replication, no off-host backup, no compaction.
//!   A disk that lies about `fdatasync` defeats the durability guarantee.
//! - Event history is kept in memory for reads and the whole file is read at open.

#![forbid(unsafe_code)]

mod codec;
mod error;
mod event_store;
mod frame;
mod log;
mod nonce_store;
#[cfg(test)]
mod test_support;

pub use error::{CorruptionKind, JournalError};
pub use event_store::DurableEventStore;
pub use frame::{JournalStream, Link, MAX_PAYLOAD_LEN};
pub use log::{HashChainLog, Recovery, VerifyReport};
pub use nonce_store::DurableNonceStore;
