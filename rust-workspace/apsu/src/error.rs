//! Error types for Apsu storage operations.

use thiserror::Error;

/// Errors that can occur during Apsu operations.
#[derive(Debug, Error)]
pub enum ApsuError {
    /// I/O error during WAL operation.
    #[error("WAL I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// CRC32 integrity check failed.
    #[error("CRC32 mismatch at sequence {sequence}: expected {expected:#010x}, got {actual:#010x}")]
    CrcMismatch {
        /// Decree sequence number.
        sequence: u64,
        /// Expected CRC.
        expected: u32,
        /// Actual CRC.
        actual: u32,
    },

    /// Hash chain integrity violation (INV-1).
    #[error("chain break at sequence {sequence}: parent hash mismatch")]
    ChainBreak {
        /// The sequence number where the break was detected.
        sequence: u64,
    },

    /// Stored decree hash does not match the recomputed hash (INV-1).
    #[error("hash mismatch at sequence {sequence}: stored hash does not match decree content")]
    HashMismatch {
        /// The sequence with the mismatched hash.
        sequence: u64,
    },

    /// Attempted rollback past a nam-tar barrier (INV-4).
    #[error("rollback blocked: nam-tar barrier at sequence {barrier_sequence}")]
    RollbackBarrier {
        /// The nam-tar decree blocking rollback.
        barrier_sequence: u64,
    },

    /// Sequence number violation (INV-2).
    #[error("sequence violation: expected {expected}, got {got}")]
    SequenceViolation {
        /// Expected sequence number.
        expected: u64,
        /// Actual sequence number.
        got: u64,
    },

    /// Signature verification failed (INV-3).
    #[error("unauthorized decree at sequence {sequence}")]
    Unauthorized {
        /// The sequence with the bad signature.
        sequence: u64,
    },

    /// Invalid WAL segment (bad magic, version mismatch, etc.)
    #[error("invalid segment: {reason}")]
    InvalidSegment {
        /// Reason.
        reason: String,
    },

    /// Decree serialization/deserialization error.
    #[error("decree codec error: {reason}")]
    CodecError {
        /// Reason.
        reason: String,
    },

    /// Attempted write to a dead Tablet.
    #[error("tablet is dead: no further decrees accepted")]
    TabletDead,

    /// Cryptographic operation failed (delegated from Nammu).
    #[error("crypto error: {reason}")]
    CryptoError {
        /// Reason.
        reason: String,
    },
}

/// Result type for Apsu operations.
pub type ApsuResult<T> = Result<T, ApsuError>;
