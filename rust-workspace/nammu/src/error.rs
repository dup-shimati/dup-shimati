//! Error types for Nammu cryptographic operations.

use thiserror::Error;

/// Errors that can occur during Nammu operations.
#[derive(Debug, Error)]
pub enum NammuError {
    /// The provided buffer is too small for the output.
    #[error("buffer too small: need {needed} bytes, got {got}")]
    BufferTooSmall {
        /// Bytes needed.
        needed: usize,
        /// Bytes available.
        got: usize,
    },

    /// Signature verification failed.
    #[error("signature verification failed")]
    SignatureInvalid,

    /// AEAD decryption failed (authentication tag mismatch).
    #[error("decryption failed: ciphertext is tampered or key is wrong")]
    DecryptionFailed,

    /// Key derivation failed.
    #[error("key derivation failed: {reason}")]
    KdfFailed {
        /// Reason for failure.
        reason: String,
    },

    /// Invalid key material.
    #[error("invalid key material: {reason}")]
    InvalidKey {
        /// Reason for invalidity.
        reason: String,
    },

    /// Entropy source failure.
    #[error("entropy source failed")]
    EntropyFailed,

    /// Invalid input parameter.
    #[error("invalid parameter: {reason}")]
    InvalidParameter {
        /// Reason for invalidity.
        reason: String,
    },

    /// Key management error (generation, storage, unlock).
    #[error("key management error: {reason}")]
    KeyError {
        /// Reason for failure.
        reason: String,
    },
}

/// Result type for Nammu operations.
pub type NammuResult<T> = Result<T, NammuError>;
