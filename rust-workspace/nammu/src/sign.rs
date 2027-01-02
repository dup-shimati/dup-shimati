//! # Sign - Ed25519 Digital Signatures
//!
//! Every decree in the Abzu is signed by the holder's Ed25519 key.
//! The signature binds the decree to the holder's authority.
//! Without a valid signature, a decree is unauthorized and triggers
//! the turtle trap (ARANUNNA).
//!
//! Key material is zeroized on drop. Private keys never leave
//! the Nammu layer except through the FFI as opaque handles.

use ed25519_dalek::{
    Signer, SigningKey, VerifyingKey, Signature,
    SECRET_KEY_LENGTH, PUBLIC_KEY_LENGTH, SIGNATURE_LENGTH,
};
use zeroize::{ZeroizeOnDrop, Zeroizing};

use crate::entropy;
use crate::error::{NammuError, NammuResult};

/// Length of a signing (private) key in bytes.
pub const SIGNING_KEY_LEN: usize = SECRET_KEY_LENGTH;
/// Length of a verifying (public) key in bytes.
pub const VERIFYING_KEY_LEN: usize = PUBLIC_KEY_LENGTH;
/// Length of a signature in bytes.
pub const SIGNATURE_LEN: usize = SIGNATURE_LENGTH;

/// An Ed25519 keypair with zeroize-on-drop for the private key.
///
/// This is the holder's identity. When the holder claims the Tablet
/// (HEGAL), a keypair is generated. The private key signs decrees.
/// The public key is the holder's identity recorded in the Abzu.
#[derive(ZeroizeOnDrop)]
pub struct Keypair {
    #[zeroize(skip)] // VerifyingKey doesn't contain secrets
    verifying: VerifyingKey,
    signing: SigningKey,
}

impl Keypair {
    /// Generate a new keypair from OS entropy.
    pub fn generate() -> NammuResult<Self> {
        let seed = Zeroizing::new(entropy::random_bytes::<32>()?);
        let signing = SigningKey::from_bytes(&seed);
        let verifying = signing.verifying_key();
        Ok(Self { verifying, signing })
    }

    /// Reconstruct a keypair from a 32-byte private key seed.
    ///
    /// Used when loading a holder's key from encrypted storage.
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        let signing = SigningKey::from_bytes(seed);
        let verifying = signing.verifying_key();
        Self { verifying, signing }
    }

    /// Sign a message. Returns the 64-byte Ed25519 signature.
    pub fn sign(&self, message: &[u8]) -> [u8; SIGNATURE_LEN] {
        let sig = self.signing.sign(message);
        sig.to_bytes()
    }

    /// Returns the public (verifying) key as 32 bytes.
    pub fn public_key(&self) -> [u8; VERIFYING_KEY_LEN] {
        self.verifying.to_bytes()
    }

    /// Returns the private key seed as 32 bytes.
    ///
    /// SECURITY: This exposes the raw private key. Only use for
    /// encrypted storage (seal with Nammu's AEAD before persisting).
    pub fn private_seed(&self) -> Zeroizing<[u8; SIGNING_KEY_LEN]> {
        Zeroizing::new(self.signing.to_bytes())
    }
}

/// Verify an Ed25519 signature against a public key and message.
///
/// Returns Ok(()) if valid, Err(SignatureInvalid) if not.
/// This function is constant-time with respect to the signature
/// and key values.
pub fn verify(
    message: &[u8],
    public_key: &[u8; VERIFYING_KEY_LEN],
    signature: &[u8; SIGNATURE_LEN],
) -> NammuResult<()> {
    let vk = VerifyingKey::from_bytes(public_key)
        .map_err(|_| NammuError::InvalidKey {
            reason: "invalid Ed25519 public key encoding".into(),
        })?;
    let sig = Signature::from_bytes(signature);
    // verify_strict rejects non-canonical encodings and small-order points,
    // closing the Ed25519 signature-malleability gap. The decree chain treats
    // a valid signature as authority-binding, so a second valid signature for
    // an already-signed message must not be forgeable.
    vk.verify_strict(message, &sig)
        .map_err(|_| NammuError::SignatureInvalid)
}

/// Verify a signature and return a boolean (convenience wrapper).
pub fn verify_bool(
    message: &[u8],
    public_key: &[u8; VERIFYING_KEY_LEN],
    signature: &[u8; SIGNATURE_LEN],
) -> bool {
    verify(message, public_key, signature).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keypair_sign_verify_roundtrip() {
        let kp = Keypair::generate().unwrap();
        let msg = b"decree: ASARU spatial_dimensions=11";
        let sig = kp.sign(msg);
        let pk = kp.public_key();
        assert!(verify(msg, &pk, &sig).is_ok());
    }

    #[test]
    fn wrong_message_fails_verification() {
        let kp = Keypair::generate().unwrap();
        let sig = kp.sign(b"original message");
        let pk = kp.public_key();
        assert!(verify(b"tampered message", &pk, &sig).is_err());
    }

    #[test]
    fn rejects_non_canonical_signature() {
        // verify_strict rejects a signature whose R component is a small-order
        // point (the all-zero encoding here), which closes the malleability gap.
        let kp = Keypair::generate().unwrap();
        let msg = b"decree content";
        let mut sig = kp.sign(msg);
        sig[..32].fill(0); // zero the R point (small-order)
        let pk = kp.public_key();
        assert!(verify(msg, &pk, &sig).is_err());
    }

    #[test]
    fn wrong_key_fails_verification() {
        let kp1 = Keypair::generate().unwrap();
        let kp2 = Keypair::generate().unwrap();
        let msg = b"decree content";
        let sig = kp1.sign(msg);
        let wrong_pk = kp2.public_key();
        assert!(verify(msg, &wrong_pk, &sig).is_err());
    }

    #[test]
    fn keypair_from_seed_is_deterministic() {
        let seed = [99u8; 32];
        let kp1 = Keypair::from_seed(&seed);
        let kp2 = Keypair::from_seed(&seed);
        assert_eq!(kp1.public_key(), kp2.public_key());

        let msg = b"deterministic test";
        assert_eq!(kp1.sign(msg), kp2.sign(msg));
    }

    #[test]
    fn different_seeds_produce_different_keys() {
        let kp1 = Keypair::from_seed(&[1u8; 32]);
        let kp2 = Keypair::from_seed(&[2u8; 32]);
        assert_ne!(kp1.public_key(), kp2.public_key());
    }
}
