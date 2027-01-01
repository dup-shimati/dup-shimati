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

use crate::kdf::{EncryptedKeyStore, KdfParams};
use crate::sign::Keypair;
use crate::error::NammuResult;
use crate::security;

/// Generate a new holder keypair and save encrypted to disk.
///
/// Returns the public key fingerprint (first 4 hex bytes).
pub fn key_generate(passphrase: &[u8], path: &Path) -> NammuResult<String> {
    key_generate_with(passphrase, path, KdfParams::default())
}

/// `key_generate` with other Argon2 cost settings.
pub fn key_generate_with(passphrase: &[u8], path: &Path, params: KdfParams) -> NammuResult<String> {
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
    let store = EncryptedKeyStore::create_with(&kp, passphrase, params)?;

    // Serialize and save
    let bytes = rmp_serde::to_vec(&store).map_err(|e| crate::error::NammuError::KeyError {
        reason: format!("serialization failed: {}", e),
    })?;
    write_new(path, &bytes).map_err(|e| crate::error::NammuError::KeyError {
        reason: format!("write failed: {}", e),
    })?;

    // Return fingerprint from the keypair we already have
    let pk = kp.public_key();
    Ok(security::redact_key(&pk))
}

/// Write a durable, owner-only file that never replaces an existing one.
fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;

    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);

    let linked = options.open(&tmp).and_then(|mut file| {
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::hard_link(&tmp, path)
    });
    let _ = fs::remove_file(&tmp);
    linked?;

    #[cfg(unix)]
    {
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
        fs::File::open(parent.unwrap_or(Path::new(".")))?.sync_all()?;
    }
    Ok(())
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

/// Derive the WAL seal key from the holder's passphrase and stored salt.
///
/// Pass the holder keystore's salt (`kdf::EncryptedKeyStore.salt`). The
/// derivation is deterministic in (passphrase, salt), so the same WAL seal key
/// is recovered across process restarts; deriving from a fresh random salt
/// would make any WAL sealed with it permanently undecryptable.
///
/// A fixed context string mixed into the passphrase domain-separates this key
/// from the keypair-encryption key (`kdf::derive_key(passphrase, salt)` without
/// the context), so compromise of one does not yield the other even though both
/// use the same salt.
pub fn derive_seal_key(
    passphrase: &[u8],
    salt: &[u8; crate::kdf::SALT_LEN],
) -> NammuResult<[u8; 32]> {
    derive_seal_key_with(passphrase, salt, KdfParams::default())
}

/// `derive_seal_key` with the cost settings of the holder keystore.
pub fn derive_seal_key_with(
    passphrase: &[u8],
    salt: &[u8; crate::kdf::SALT_LEN],
    params: KdfParams,
) -> NammuResult<[u8; 32]> {
    let context = b"dup-shimati-wal-seal-v1";
    let mut combined = Vec::with_capacity(passphrase.len() + context.len());
    combined.extend_from_slice(passphrase);
    combined.extend_from_slice(context);

    let key = crate::kdf::derive_key_with(&combined, salt, params);

    // Zeroize combined (holds the passphrase).
    combined.fill(0);

    key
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
        let salt = [7u8; crate::kdf::SALT_LEN];
        let key = derive_seal_key(b"my-passphrase", &salt).unwrap();
        assert_ne!(key, [0u8; 32]);
        // Same passphrase + salt -> same key, so a sealed WAL stays decryptable
        // across restarts.
        let key2 = derive_seal_key(b"my-passphrase", &salt).unwrap();
        assert_eq!(key, key2);
        // Domain separation: the seal key differs from the keypair-encryption
        // key derived from the same passphrase and salt without the context.
        let keystore_key = crate::kdf::derive_key(b"my-passphrase", &salt).unwrap();
        assert_ne!(key, keystore_key);
    }
}
