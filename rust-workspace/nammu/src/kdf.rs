//! # KDF - Argon2id Key Derivation
//!
//! The holder's private key is stored encrypted on disk. The
//! encryption key is derived from the holder's passphrase using
//! Argon2id - a memory-hard KDF that resists GPU/ASIC attacks.
//!
//! Parameters are deliberately aggressive: 128 MB memory, 3
//! iterations, 4-lane parallelism. This makes brute-force
//! passphrase attacks expensive while remaining tolerable for
//! interactive use (~1 second on modern hardware).

use argon2::{Argon2, Algorithm, Version, Params};
use zeroize::Zeroize;

use crate::entropy;
use crate::error::{NammuError, NammuResult};

/// Length of the KDF salt in bytes.
pub const SALT_LEN: usize = 32;
/// Length of the derived key in bytes.
pub const DERIVED_KEY_LEN: usize = 32;

/// Argon2id parameters for holder key derivation.
///
/// These are deliberately aggressive for passphrase protection:
/// - 128 MB memory cost (m_cost = 131072 KiB)
/// - 3 time iterations (t_cost)
/// - 4 parallelism lanes (p_cost)
///
/// Estimated wall-clock time: ~1 second on modern desktop CPU.
/// This is acceptable for an operation that happens once per session
/// (holder login), not per decree.
const ARGON2_M_COST: u32 = 131072; // 128 MB in KiB
const ARGON2_T_COST: u32 = 3;
const ARGON2_P_COST: u32 = 4;

/// Derive a 32-byte key from a passphrase and salt using Argon2id.
///
/// The salt should be randomly generated (use `generate_salt`) and
/// stored alongside the encrypted key material. It does not need to
/// be secret.
pub fn derive_key(
    passphrase: &[u8],
    salt: &[u8; SALT_LEN],
) -> NammuResult<[u8; DERIVED_KEY_LEN]> {
    let params = Params::new(
        ARGON2_M_COST,
        ARGON2_T_COST,
        ARGON2_P_COST,
        Some(DERIVED_KEY_LEN),
    ).map_err(|e| NammuError::KdfFailed {
        reason: format!("invalid Argon2 parameters: {}", e),
    })?;

    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut output = [0u8; DERIVED_KEY_LEN];
    argon2.hash_password_into(passphrase, salt, &mut output)
        .map_err(|e| NammuError::KdfFailed {
            reason: format!("Argon2id derivation failed: {}", e),
        })?;

    Ok(output)
}

/// Generate a random salt for key derivation.
pub fn generate_salt() -> NammuResult<[u8; SALT_LEN]> {
    entropy::random_bytes()
}

/// Derive a key and zeroize the passphrase afterward.
///
/// Convenience wrapper that ensures the passphrase is cleaned
/// from memory after derivation.
pub fn derive_key_and_zeroize(
    passphrase: &mut Vec<u8>,
    salt: &[u8; SALT_LEN],
) -> NammuResult<[u8; DERIVED_KEY_LEN]> {
    let result = derive_key(passphrase, salt);
    passphrase.zeroize();
    result
}

/// Holder key storage format.
///
/// This struct represents the on-disk format for a holder's
/// encrypted private key. The salt and sealed_key are stored
/// in cleartext; the private key inside sealed_key is encrypted
/// with a key derived from the holder's passphrase.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct EncryptedKeyStore {
    /// The salt used for Argon2id derivation.
    pub salt: [u8; SALT_LEN],
    /// The sealed (encrypted) private key.
    /// Format: nonce (24 bytes) || ciphertext (32 bytes) || tag (16 bytes)
    pub sealed_key: Vec<u8>,
    /// The public key (not encrypted - needed for identification).
    pub public_key: [u8; 32],
}

impl EncryptedKeyStore {
    /// Create a new encrypted key store from a keypair and passphrase.
    pub fn create(
        keypair: &crate::sign::Keypair,
        passphrase: &[u8],
    ) -> NammuResult<Self> {
        let salt = generate_salt()?;
        let derived = derive_key(passphrase, &salt)?;
        let private_seed = keypair.private_seed();
        let sealed_key = crate::seal::seal(&derived, &private_seed)?;

        Ok(Self {
            salt,
            sealed_key,
            public_key: keypair.public_key(),
        })
    }

    /// Decrypt the private key and reconstruct the keypair.
    pub fn unlock(&self, passphrase: &[u8]) -> NammuResult<crate::sign::Keypair> {
        let derived = derive_key(passphrase, &self.salt)?;
        let private_seed_vec = crate::seal::open(&derived, &self.sealed_key)?;

        if private_seed_vec.len() != 32 {
            return Err(NammuError::InvalidKey {
                reason: "decrypted key has wrong length".into(),
            });
        }

        let mut seed = [0u8; 32];
        seed.copy_from_slice(&private_seed_vec);
        let kp = crate::sign::Keypair::from_seed(&seed);
        seed.zeroize();

        // Verify the reconstructed key matches the stored public key
        if kp.public_key() != self.public_key {
            return Err(NammuError::InvalidKey {
                reason: "decrypted key does not match stored public key".into(),
            });
        }

        Ok(kp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign::Keypair;

    #[test]
    fn derive_key_is_deterministic() {
        let pass = b"holder-passphrase-123";
        let salt = [42u8; SALT_LEN];
        let k1 = derive_key(pass, &salt).unwrap();
        let k2 = derive_key(pass, &salt).unwrap();
        assert_eq!(k1, k2);
    }

    #[test]
    fn different_salts_produce_different_keys() {
        let pass = b"same-passphrase";
        let s1 = [1u8; SALT_LEN];
        let s2 = [2u8; SALT_LEN];
        let k1 = derive_key(pass, &s1).unwrap();
        let k2 = derive_key(pass, &s2).unwrap();
        assert_ne!(k1, k2);
    }

    #[test]
    fn different_passphrases_produce_different_keys() {
        let salt = [42u8; SALT_LEN];
        let k1 = derive_key(b"password1", &salt).unwrap();
        let k2 = derive_key(b"password2", &salt).unwrap();
        assert_ne!(k1, k2);
    }

    #[test]
    fn encrypted_keystore_roundtrip() {
        let kp = Keypair::generate().unwrap();
        let passphrase = b"test-passphrase";

        let store = EncryptedKeyStore::create(&kp, passphrase).unwrap();
        let recovered = store.unlock(passphrase).unwrap();

        assert_eq!(kp.public_key(), recovered.public_key());

        // Sign with both and verify signatures match
        let msg = b"test message";
        assert_eq!(kp.sign(msg), recovered.sign(msg));
    }

    #[test]
    fn wrong_passphrase_fails_unlock() {
        let kp = Keypair::generate().unwrap();
        let store = EncryptedKeyStore::create(&kp, b"correct").unwrap();
        assert!(store.unlock(b"wrong").is_err());
    }
}
