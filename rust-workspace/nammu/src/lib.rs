//! # Nammu - Primordial Entropy and Cryptographic Foundation
//!
//! Layer 0 of the Dup Shimati (Tablet of Destinies) system.
//!
//! Named after Nammu, the Sumerian primordial sea goddess from whom
//! all existence emerged. This crate provides the cryptographic
//! substrate upon which all other layers rest.
//!
//! ## Design Principles
//!
//! - All secret key material is zeroized on drop
//! - All comparisons involving secrets are constant-time
//! - No heap allocations cross the FFI boundary
//! - Every function is deterministic given the same entropy input
//! - Specification version: 1.0
//!
//! ## Algorithms
//!
//! | Purpose          | Algorithm           | Expected Lifetime |
//! |------------------|---------------------|-------------------|
//! | Hashing          | BLAKE3 (256-bit)    | 50 years          |
//! | Signatures       | Ed25519             | 30 years          |
//! | AEAD Encryption  | XChaCha20-Poly1305  | 40 years          |
//! | Key Derivation   | Argon2id            | 50 years          |
//! | CSPRNG           | ChaCha20-based      | 50 years          |

#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

pub mod entropy;
pub mod hash;
pub mod sign;
pub mod seal;
pub mod kdf;
pub mod error;
pub mod ffi;
pub mod security;
pub mod config;
pub mod holder;

/// Specification version embedded in all outputs.
pub const SPEC_MAJOR: u16 = 1;
/// Specification minor version.
pub const SPEC_MINOR: u16 = 0;

/// Crypto algorithm identifiers with expected lifetimes (years).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CryptoAlgorithm {
    /// BLAKE3 256-bit hash. Expected lifetime: 50 years.
    Blake3 = 0x01,
    /// Ed25519 digital signature. Expected lifetime: 30 years.
    Ed25519 = 0x02,
    /// XChaCha20-Poly1305 AEAD. Expected lifetime: 40 years.
    XChaCha20Poly1305 = 0x03,
    /// Argon2id key derivation. Expected lifetime: 50 years.
    Argon2id = 0x04,
}

impl CryptoAlgorithm {
    /// Returns the expected lifetime in years for this algorithm.
    pub fn expected_lifetime_years(&self) -> u32 {
        match self {
            Self::Blake3 => 50,
            Self::Ed25519 => 30,
            Self::XChaCha20Poly1305 => 40,
            Self::Argon2id => 50,
        }
    }
}
