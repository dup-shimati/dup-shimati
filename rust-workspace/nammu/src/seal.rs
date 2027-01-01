//! # Seal - XChaCha20-Poly1305 Authenticated Encryption
//!
//! Decree payloads are encrypted at rest in the Abzu WAL.
//! Headers (sequence, timestamp, type, parent hash) remain cleartext
//! for indexing. The signature covers the ciphertext (encrypt-then-sign).
//!
//! XChaCha20-Poly1305 provides:
//! - 256-bit key security
//! - 192-bit nonce (safe for random nonce generation - collision
//!   probability negligible up to 2^96 messages per key)
//! - Authentication tag prevents undetected tampering
//!
//! All key material is zeroized on drop.

use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit},
};

use crate::entropy;
use crate::error::{NammuError, NammuResult};

/// Length of an encryption key in bytes.
pub const KEY_LEN: usize = 32;
/// Length of a nonce in bytes (XChaCha20 uses 24-byte nonces).
pub const NONCE_LEN: usize = 24;
/// Length of the authentication tag in bytes.
pub const TAG_LEN: usize = 16;

/// Encrypt plaintext with XChaCha20-Poly1305.
///
/// Returns (nonce, ciphertext) where ciphertext includes the 16-byte
/// authentication tag appended. The nonce is randomly generated.
///
/// Total output size = NONCE_LEN + plaintext.len() + TAG_LEN
pub fn seal(key: &[u8; KEY_LEN], plaintext: &[u8]) -> NammuResult<Vec<u8>> {
    let nonce_bytes: [u8; NONCE_LEN] = entropy::random_bytes()?;
    let nonce = XNonce::from(nonce_bytes);

    let cipher = XChaCha20Poly1305::new_from_slice(key)
        .map_err(|_| NammuError::InvalidKey {
            reason: "invalid AEAD key".into(),
        })?;

    let ciphertext = cipher.encrypt(&nonce, plaintext)
        .map_err(|_| NammuError::InvalidParameter {
            reason: "encryption failed".into(),
        })?;

    // Prepend nonce to ciphertext
    let mut output = Vec::with_capacity(NONCE_LEN + ciphertext.len());
    output.extend_from_slice(&nonce_bytes);
    output.extend_from_slice(&ciphertext);
    Ok(output)
}

/// Decrypt ciphertext produced by `seal`.
///
/// Input format: nonce (24 bytes) || ciphertext || tag (16 bytes).
/// Returns the plaintext on success.
pub fn open(key: &[u8; KEY_LEN], sealed: &[u8]) -> NammuResult<Vec<u8>> {
    if sealed.len() < NONCE_LEN + TAG_LEN {
        return Err(NammuError::BufferTooSmall {
            needed: NONCE_LEN + TAG_LEN,
            got: sealed.len(),
        });
    }

    let (nonce_bytes, ciphertext) = sealed.split_at(NONCE_LEN);
    let nonce = XNonce::try_from(nonce_bytes).map_err(|_| NammuError::DecryptionFailed)?;

    let cipher = XChaCha20Poly1305::new_from_slice(key)
        .map_err(|_| NammuError::InvalidKey {
            reason: "invalid AEAD key".into(),
        })?;

    cipher.decrypt(&nonce, ciphertext)
        .map_err(|_| NammuError::DecryptionFailed)
}

/// Seal with a specific nonce (for deterministic encryption in tests).
///
/// WARNING: Nonce reuse with the same key is catastrophic.
/// Only use this for testing or when the nonce is derived
/// deterministically from unique input (e.g., decree sequence number).
pub fn seal_with_nonce(
    key: &[u8; KEY_LEN],
    nonce: &[u8; NONCE_LEN],
    plaintext: &[u8],
) -> NammuResult<Vec<u8>> {
    let xnonce = XNonce::from(*nonce);

    let cipher = XChaCha20Poly1305::new_from_slice(key)
        .map_err(|_| NammuError::InvalidKey {
            reason: "invalid AEAD key".into(),
        })?;

    let ciphertext = cipher.encrypt(&xnonce, plaintext)
        .map_err(|_| NammuError::InvalidParameter {
            reason: "encryption failed".into(),
        })?;

    let mut output = Vec::with_capacity(NONCE_LEN + ciphertext.len());
    output.extend_from_slice(nonce);
    output.extend_from_slice(&ciphertext);
    Ok(output)
}

/// Generate a fresh encryption key from OS entropy.
pub fn generate_key() -> NammuResult<[u8; KEY_LEN]> {
    entropy::random_bytes()
}

// The cipher holds a copy of the key. Fails to build if it stops wiping it.
const _: fn() = || {
    fn wipes_on_drop<T: zeroize::ZeroizeOnDrop>() {}
    wipes_on_drop::<XChaCha20Poly1305>();
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_open_roundtrip() {
        let key = generate_key().unwrap();
        let plaintext = b"me spatial_dimensions 11";
        let sealed = seal(&key, plaintext).unwrap();
        let opened = open(&key, &sealed).unwrap();
        assert_eq!(plaintext.as_slice(), opened.as_slice());
    }

    #[test]
    fn wrong_key_fails() {
        let key1 = generate_key().unwrap();
        let key2 = generate_key().unwrap();
        let sealed = seal(&key1, b"secret decree").unwrap();
        assert!(open(&key2, &sealed).is_err());
    }

    #[test]
    fn tampered_ciphertext_fails() {
        let key = generate_key().unwrap();
        let mut sealed = seal(&key, b"authentic decree").unwrap();
        // Flip a byte in the ciphertext (after the nonce)
        if sealed.len() > NONCE_LEN + 1 {
            sealed[NONCE_LEN + 1] ^= 0xFF;
        }
        assert!(open(&key, &sealed).is_err());
    }

    #[test]
    fn truncated_input_fails() {
        let key = generate_key().unwrap();
        let short = [0u8; 10]; // Too short to contain nonce + tag
        assert!(open(&key, &short).is_err());
    }

    #[test]
    fn seal_output_larger_than_input() {
        let key = generate_key().unwrap();
        let plaintext = b"test";
        let sealed = seal(&key, plaintext).unwrap();
        // Output = nonce (24) + plaintext (4) + tag (16) = 44
        assert_eq!(sealed.len(), NONCE_LEN + plaintext.len() + TAG_LEN);
    }

    #[test]
    fn deterministic_seal_is_reproducible() {
        let key = [42u8; KEY_LEN];
        let nonce = [7u8; NONCE_LEN];
        let plaintext = b"deterministic test";
        let sealed1 = seal_with_nonce(&key, &nonce, plaintext).unwrap();
        let sealed2 = seal_with_nonce(&key, &nonce, plaintext).unwrap();
        assert_eq!(sealed1, sealed2);
        // And it decrypts correctly
        let opened = open(&key, &sealed1).unwrap();
        assert_eq!(plaintext.as_slice(), opened.as_slice());
    }
}
