//! # Hash - BLAKE3 Cryptographic Hashing
//!
//! All hashing in the Dup Shimati system uses BLAKE3 (256-bit).
//! This includes decree chain integrity, content addressing,
//! configuration fingerprinting, and the MESHARU operation
//! (full system state hash).
//!
//! BLAKE3 was chosen for: speed (3-7x faster than SHA-256),
//! security (256-bit, no known weaknesses), streaming support,
//! keyed mode for MAC, and derive-key mode for KDF.

use blake3;

/// Length of a BLAKE3 hash output in bytes.
pub const HASH_LEN: usize = 32;

/// A 32-byte BLAKE3 hash.
pub type Hash = [u8; HASH_LEN];

/// Compute the BLAKE3 hash of a byte slice.
///
/// This is the primary hashing function used throughout the system:
/// decree chain links, content addressing, configuration hashing.
pub fn hash(data: &[u8]) -> Hash {
    *blake3::hash(data).as_bytes()
}

/// Compute the BLAKE3 hash of multiple byte slices (concatenated).
///
/// Equivalent to hashing the concatenation of all slices, but
/// without allocating a single contiguous buffer.
pub fn hash_many(parts: &[&[u8]]) -> Hash {
    let mut hasher = blake3::Hasher::new();
    for part in parts {
        hasher.update(part);
    }
    *hasher.finalize().as_bytes()
}

/// A streaming hasher for large or incremental data.
///
/// Used by the MESHARU operation (full system state hash) which
/// streams the entire Abzu content through the hasher without
/// loading it all into memory.
pub struct StreamingHasher {
    inner: blake3::Hasher,
    bytes_processed: u64,
}

impl StreamingHasher {
    /// Create a new streaming hasher.
    pub fn new() -> Self {
        Self {
            inner: blake3::Hasher::new(),
            bytes_processed: 0,
        }
    }

    /// Feed data into the hasher.
    pub fn update(&mut self, data: &[u8]) {
        self.inner.update(data);
        self.bytes_processed += data.len() as u64;
    }

    /// Finalize and return the hash.
    pub fn finalize(self) -> Hash {
        *self.inner.finalize().as_bytes()
    }

    /// Returns the total number of bytes processed so far.
    pub fn bytes_processed(&self) -> u64 {
        self.bytes_processed
    }
}

impl Default for StreamingHasher {
    fn default() -> Self {
        Self::new()
    }
}

/// Keyed BLAKE3 hash (MAC). Used for authenticated decree payloads.
///
/// The key must be exactly 32 bytes.
pub fn keyed_hash(key: &[u8; 32], data: &[u8]) -> Hash {
    *blake3::keyed_hash(key, data).as_bytes()
}

/// Derive a subkey from a context string and input key material.
///
/// Uses BLAKE3's derive_key mode. The context string should be
/// unique to the derivation purpose (e.g., "dup-shimati decree-encryption v1").
pub fn derive_key(context: &str, input_key_material: &[u8]) -> Hash {
    let mut output = [0u8; 32];
    let mut deriver = blake3::Hasher::new_derive_key(context);
    deriver.update(input_key_material);
    let mut reader = deriver.finalize_xof();
    reader.fill(&mut output);
    output
}

/// Verify that data matches an expected hash. Constant-time comparison.
pub fn verify(data: &[u8], expected: &Hash) -> bool {
    let actual = hash(data);
    constant_time_eq(&actual, expected)
}

/// Constant-time byte comparison to prevent timing side channels.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    // Delegate to subtle so the optimizer cannot turn this into an early-exit
    // or vectorized data-dependent branch.
    use subtle::ConstantTimeEq;
    a.ct_eq(b).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_deterministic() {
        let data = b"the word cannot be reversed";
        assert_eq!(hash(data), hash(data));
    }

    #[test]
    fn hash_different_inputs_differ() {
        assert_ne!(hash(b"apsu"), hash(b"tiamat"));
    }

    #[test]
    fn hash_many_matches_concatenation() {
        let a = b"hello ";
        let b = b"world";
        let mut combined = Vec::new();
        combined.extend_from_slice(a);
        combined.extend_from_slice(b);
        assert_eq!(hash_many(&[a, b]), hash(&combined));
    }

    #[test]
    fn streaming_hasher_matches_oneshot() {
        let data = b"the me of the underworld are established";
        let mut streamer = StreamingHasher::new();
        streamer.update(&data[..10]);
        streamer.update(&data[10..]);
        assert_eq!(streamer.finalize(), hash(data));
    }

    #[test]
    fn keyed_hash_differs_by_key() {
        let data = b"decree payload";
        let key1 = [1u8; 32];
        let key2 = [2u8; 32];
        assert_ne!(keyed_hash(&key1, data), keyed_hash(&key2, data));
    }

    #[test]
    fn verify_correct_data_passes() {
        let data = b"valid decree";
        let h = hash(data);
        assert!(verify(data, &h));
    }

    #[test]
    fn verify_tampered_data_fails() {
        let data = b"valid decree";
        let h = hash(data);
        assert!(!verify(b"tampered decree", &h));
    }

    #[test]
    fn constant_time_eq_works() {
        assert!(constant_time_eq(b"same", b"same"));
        assert!(!constant_time_eq(b"diff", b"rent"));
        assert!(!constant_time_eq(b"short", b"longer"));
    }
}
