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
use zeroize::{Zeroize, Zeroizing};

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

/// Argon2id cost settings of one key file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct KdfParams {
    /// Memory cost in KiB, from 64 MiB to 4 GiB.
    pub memory_kib: u32,
    /// Passes over the memory, from 3 to 64.
    pub iterations: u32,
    /// Parallel lanes, from 1 to 64.
    pub lanes: u32,
}

impl Default for KdfParams {
    fn default() -> Self {
        Self { memory_kib: ARGON2_M_COST, iterations: ARGON2_T_COST, lanes: ARGON2_P_COST }
    }
}

impl KdfParams {
    /// Refuse settings that weaken the key or could never finish. The upper
    /// bounds also cover a key file that someone has edited.
    pub fn check(&self) -> NammuResult<()> {
        let ok = (65536..=4 * 1024 * 1024).contains(&self.memory_kib)
            && (3..=64).contains(&self.iterations)
            && (1..=64).contains(&self.lanes);
        if ok {
            Ok(())
        } else {
            Err(NammuError::KdfFailed { reason: format!("Argon2 settings out of range: {self:?}") })
        }
    }
}

/// Derive a 32-byte key from a passphrase and salt using Argon2id.
///
/// The salt should be randomly generated (use `generate_salt`) and
/// stored alongside the encrypted key material. It does not need to
/// be secret.
pub fn derive_key(
    passphrase: &[u8],
    salt: &[u8; SALT_LEN],
) -> NammuResult<Zeroizing<[u8; DERIVED_KEY_LEN]>> {
    derive_key_with(passphrase, salt, KdfParams::default())
}

/// `derive_key` with the cost settings of a particular key file.
pub fn derive_key_with(
    passphrase: &[u8],
    salt: &[u8; SALT_LEN],
    cost: KdfParams,
) -> NammuResult<Zeroizing<[u8; DERIVED_KEY_LEN]>> {
    cost.check()?;
    let params = Params::new(
        cost.memory_kib,
        cost.iterations,
        cost.lanes,
        Some(DERIVED_KEY_LEN),
    ).map_err(|e| NammuError::KdfFailed {
        reason: format!("invalid Argon2 parameters: {}", e),
    })?;

    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut output = Zeroizing::new([0u8; DERIVED_KEY_LEN]);
    argon2.hash_password_into(passphrase, salt, output.as_mut_slice())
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
) -> NammuResult<Zeroizing<[u8; DERIVED_KEY_LEN]>> {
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
    /// Cost settings, absent when they are the defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kdf: Option<KdfParams>,
}

impl EncryptedKeyStore {
    /// Create a new encrypted key store from a keypair and passphrase.
    pub fn create(
        keypair: &crate::sign::Keypair,
        passphrase: &[u8],
    ) -> NammuResult<Self> {
        Self::create_with(keypair, passphrase, KdfParams::default())
    }

    /// `create` with other cost settings, which the store then records.
    pub fn create_with(
        keypair: &crate::sign::Keypair,
        passphrase: &[u8],
        params: KdfParams,
    ) -> NammuResult<Self> {
        let salt = generate_salt()?;
        let derived = derive_key_with(passphrase, &salt, params)?;
        let private_seed = keypair.private_seed();
        let sealed_key = crate::seal::seal(&derived, private_seed.as_slice())?;

        Ok(Self {
            salt,
            sealed_key,
            public_key: keypair.public_key(),
            kdf: (params != KdfParams::default()).then_some(params),
        })
    }

    /// The cost settings this store was sealed with.
    pub fn params(&self) -> KdfParams {
        self.kdf.unwrap_or_default()
    }

    /// Decrypt the private key and reconstruct the keypair.
    pub fn unlock(&self, passphrase: &[u8]) -> NammuResult<crate::sign::Keypair> {
        let derived = derive_key_with(passphrase, &self.salt, self.params())?;
        let private_seed_vec = Zeroizing::new(crate::seal::open(&derived, &self.sealed_key)?);

        if private_seed_vec.len() != 32 {
            return Err(NammuError::InvalidKey {
                reason: "decrypted key has wrong length".into(),
            });
        }

        let mut seed = Zeroizing::new([0u8; 32]);
        seed.copy_from_slice(&private_seed_vec);
        let kp = crate::sign::Keypair::from_seed(&seed);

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

    const LIGHT: KdfParams = KdfParams { memory_kib: 65536, iterations: 3, lanes: 1 };

    /// Older builds read a three-field record. Default settings must keep it.
    #[test]
    fn default_settings_keep_the_old_key_file_layout() {
        let kp = Keypair::generate().unwrap();
        let store = EncryptedKeyStore::create(&kp, b"pass").unwrap();
        let bytes = rmp_serde::to_vec(&store).unwrap();
        let old: ([u8; SALT_LEN], Vec<u8>, [u8; 32]) = rmp_serde::from_slice(&bytes).unwrap();
        assert_eq!(old.2, kp.public_key());
    }

    #[test]
    fn a_key_file_remembers_its_own_settings() {
        let kp = Keypair::generate().unwrap();
        let store = EncryptedKeyStore::create_with(&kp, b"pass", LIGHT).unwrap();
        let bytes = rmp_serde::to_vec(&store).unwrap();
        let mut back: EncryptedKeyStore = rmp_serde::from_slice(&bytes).unwrap();
        assert_eq!(back.params(), LIGHT);
        assert!(back.unlock(b"pass").is_ok());
        back.kdf = None;
        assert!(back.unlock(b"pass").is_err(), "the settings did not reach Argon2");
    }

    #[test]
    fn settings_outside_the_range_are_refused() {
        for params in [
            KdfParams { memory_kib: 1024, ..LIGHT },
            KdfParams { memory_kib: u32::MAX, ..LIGHT },
            KdfParams { iterations: 1, ..LIGHT },
            KdfParams { iterations: 1000, ..LIGHT },
            KdfParams { lanes: 0, ..LIGHT },
        ] {
            let salt = generate_salt().unwrap();
            assert!(derive_key_with(b"pass", &salt, params).is_err(), "{params:?}");
        }
    }

    /// Secrets come back in a wrapper that wipes them, so no caller can
    /// forget to. This fails to compile if that stops being true.
    #[test]
    fn secrets_are_returned_ready_to_wipe() {
        fn wiped(_: &zeroize::Zeroizing<[u8; 32]>) {}
        let kp = Keypair::generate().unwrap();
        let salt = generate_salt().unwrap();
        wiped(&kp.private_seed());
        wiped(&derive_key_with(b"pass", &salt, LIGHT).unwrap());
        wiped(&crate::holder::derive_seal_key_with(b"pass", &salt, LIGHT).unwrap());
    }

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
