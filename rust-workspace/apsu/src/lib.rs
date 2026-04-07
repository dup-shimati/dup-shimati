//! # Apsu - The Ordered Substrate
//!
//! Layer 1a of the Dup Shimati system.
//!
//! Named after Apsu, the Sumerian/Akkadian personification of the
//! primordial sweet (fresh) water beneath the earth. Apsu is the
//! deterministic, ordered complement to Tiamat's chaos. Together
//! their mingling produces creation.
//!
//! Apsu handles:
//! - Append-only WAL (Write-Ahead Log) for decree persistence
//! - BLAKE3 hash chain integrity
//! - Segment management (64MB segment files)
//! - Snapshot creation and restoration
//! - Rollback to snapshot (respecting nam-tar barriers)
//! - State index for decree lookup
//! - Copy-on-write fork for turtle trap
//! - Decree payload encryption/decryption
//!
//! ## Key Invariant
//!
//! The word cannot be reversed. Decrees are append-only.
//! The hash chain is never broken. Rollback rewinds the pointer
//! but never deletes. Nam-tar decrees create barriers that
//! rollback cannot cross.

#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

pub mod decree;
pub mod wal;
pub mod index;
pub mod snapshot;
pub mod ffi;
pub mod error;
pub mod batch;
pub mod erasure;

/// Maximum segment file size in bytes (64 MB).
pub const SEGMENT_MAX_SIZE: u64 = 64 * 1024 * 1024;
