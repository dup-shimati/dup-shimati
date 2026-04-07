//! # Holder Key Management
//!
//! CLI-callable functions for generating, storing, and unlocking
//! the holder's Ed25519 keypair. The private key is encrypted at
//! rest using Argon2id-derived key + XChaCha20-Poly1305.
//!
//! ## Workflow
//!
//! 1. `key_generate(passphrase, path)` -> creates encrypted keystore
//! 2. `key_show(path)` -> shows public key fingerprint (no passphrase needed)
//! 3. `key_unlock(passphrase, path)` -> returns Keypair for signing decrees
//! 4. The seal key for WAL encryption is derived from the same passphrase

use std::path::Path;
use std::fs;

use crate::kdf::EncryptedKeyStore;
use crate::sign::Keypair;
use crate::seal;
use crate::error::NammuResult;
use crate::security;

/// Generate a new holder keypair and save encrypted to disk.
///
/// Returns the public key fingerprint (first 4 hex bytes).
pub fn key_generate(passphrase: &[u8], path: &Path) -> NammuResult<String> {
    if path.exists() {
        return Err(crate::error::NammuError::KeyError {
            reason: format!("key file already exists: {}", path.display()),
        });
    }

    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| crate::error::NammuError::KeyError {
            reason: format!("cannot create directory: {}", e),
        })?;
    }

    // Generate a fresh keypair
    let kp = Keypair::generate()?;

    // Create the encrypted keystore
    let store = EncryptedKeyStore::create(&kp, passphrase)?;

    // Serialize and save
    let bytes = rmp_serde::to_vec(&store).map_err(|e| crate::error::NammuError::KeyError {
        reason: format!("serialization failed: {}", e),
    })?;
    fs::write(path, &bytes).map_err(|e| crate::error::NammuError::KeyError {
        reason: format!("write failed: {}", e),
    })?;

    // Return fingerprint from the keypair we already have
    let pk = kp.public_key();
    Ok(security::redact_key(&pk))
}

/// Show the public key fingerprint from an encrypted keystore.
///
/// Does NOT require the passphrase - the public key is stored
/// alongside the encrypted private key.
pub fn key_show(path: &Path) -> NammuResult<KeyInfo> {
    let bytes = fs::read(path).map_err(|e| crate::error::NammuError::KeyError {
        reason: format!("read failed: {}", e),
    })?;
    let store: EncryptedKeyStore = rmp_serde::from_slice(&bytes)
        .map_err(|e| crate::error::NammuError::KeyError {
            reason: format!("deserialization failed: {}", e),
        })?;

    Ok(KeyInfo {
        fingerprint: security::redact_key(&store.public_key),
        public_key: store.public_key,
        path: path.to_path_buf(),
    })
}

/// Unlock the holder's keypair from an encrypted keystore.
pub fn key_unlock(passphrase: &[u8], path: &Path) -> NammuResult<Keypair> {
    let bytes = fs::read(path).map_err(|e| crate::error::NammuError::KeyError {
        reason: format!("read failed: {}", e),
    })?;
    let store: EncryptedKeyStore = rmp_serde::from_slice(&bytes)
        .map_err(|e| crate::error::NammuError::KeyError {
            reason: format!("deserialization failed: {}", e),
        })?;

    store.unlock(passphrase)
}

/// Derive the WAL seal key from the holder's passphrase.
///
/// Uses a SEPARATE salt from the keypair encryption to ensure
/// the WAL key and keypair encryption key are independent.
/// Compromise of one does not compromise the other.
pub fn derive_seal_key(passphrase: &[u8]) -> NammuResult<[u8; 32]> {
    // Use a fixed context string to derive a different key than
    // the keypair encryption. This is safe because Argon2id's
    // output is pseudorandom and the context differentiates.
    let context = b"dup-shimati-wal-seal-v1";
    let mut combined = Vec::with_capacity(passphrase.len() + context.len());
    combined.extend_from_slice(passphrase);
    combined.extend_from_slice(context);

    let salt = crate::kdf::generate_salt()?;
    let key = crate::kdf::derive_key(&combined, &salt)?;

    // Zeroize combined
    for b in &mut combined { *b = 0; }

    Ok(key)
}

/// Public key information (safe to display).
pub struct KeyInfo {
    /// Redacted fingerprint (e.g., "holder:abcd...")
    pub fingerprint: String,
    /// Full public key bytes
    pub public_key: [u8; 32],
    /// Path to the keystore file
    pub path: std::path::PathBuf,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_generate_and_unlock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("holder.key");

        let fingerprint = key_generate(b"test-passphrase", &path).unwrap();
        assert!(fingerprint.starts_with("holder:"));
        assert!(path.exists());

        // Unlock with correct passphrase
        let kp = key_unlock(b"test-passphrase", &path).unwrap();
        assert_ne!(kp.public_key(), [0u8; 32]);

        // Wrong passphrase fails
        let result = key_unlock(b"wrong-passphrase", &path);
        assert!(result.is_err());
    }

    #[test]
    fn key_show_without_passphrase() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("holder.key");

        key_generate(b"secret", &path).unwrap();

        let info = key_show(&path).unwrap();
        assert!(info.fingerprint.starts_with("holder:"));
        assert_ne!(info.public_key, [0u8; 32]);
    }

    #[test]
    fn key_generate_refuses_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("holder.key");

        key_generate(b"first", &path).unwrap();
        let result = key_generate(b"second", &path);
        assert!(result.is_err(), "should refuse to overwrite existing key");
    }

    #[test]
    fn seal_key_derivation() {
        let key = derive_seal_key(b"my-passphrase").unwrap();
        assert_ne!(key, [0u8; 32]);
        // Different invocations produce different keys (different salts)
        let key2 = derive_seal_key(b"my-passphrase").unwrap();
        assert_ne!(key, key2); // Different salts -> different keys
    }
}
