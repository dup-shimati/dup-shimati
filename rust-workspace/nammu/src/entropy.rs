//! # Entropy - Cryptographically Secure Random Number Generation
//!
//! The deepest substrate of Nammu. All randomness in the system
//! flows from this module. It wraps the OS CSPRNG via ChaCha20-based
//! `rand` to provide deterministic-when-seeded and secure-by-default
//! random byte generation.
//!
//! In Sumerian cosmology, Nammu is the undifferentiated potential
//! from which all form emerges. This module IS that potential.

use rand::RngCore;
use rand::rngs::OsRng;
use rand_chacha::ChaCha20Rng;
use rand::SeedableRng;
use zeroize::Zeroize;

use crate::error::{NammuError, NammuResult};

/// Fill a buffer with cryptographically secure random bytes.
///
/// Uses the OS-provided CSPRNG (getrandom/urandom).
/// This is the primary entropy source for all key generation,
/// nonce generation, and stochastic processes in the system.
pub fn fill_random(buf: &mut [u8]) -> NammuResult<()> {
    OsRng.try_fill_bytes(buf).map_err(|_| NammuError::EntropyFailed)
}

/// Generate a fixed-size array of random bytes.
pub fn random_bytes<const N: usize>() -> NammuResult<[u8; N]> {
    let mut buf = [0u8; N];
    fill_random(&mut buf)?;
    Ok(buf)
}

/// A seedable, deterministic CSPRNG for reproducible exploration.
///
/// Used by Tiamat for generating candidate configurations that can
/// be replayed from a known seed. NOT for cryptographic key generation
/// (use `fill_random` for that).
///
/// The seed is zeroized on drop to prevent leaking the exploration
/// state.
pub struct DeterministicRng {
    inner: ChaCha20Rng,
    seed: [u8; 32],
}

impl DeterministicRng {
    /// Create a new deterministic RNG from a 32-byte seed.
    pub fn from_seed(seed: [u8; 32]) -> Self {
        Self {
            inner: ChaCha20Rng::from_seed(seed),
            seed,
        }
    }

    /// Create a new deterministic RNG from OS entropy.
    pub fn from_entropy() -> NammuResult<Self> {
        let seed: [u8; 32] = random_bytes()?;
        Ok(Self::from_seed(seed))
    }

    /// Fill a buffer with deterministic random bytes.
    pub fn fill(&mut self, buf: &mut [u8]) {
        self.inner.fill_bytes(buf);
    }

    /// Generate a random f64 in [0, 1).
    pub fn gen_f64(&mut self) -> f64 {
        let mut bytes = [0u8; 8];
        self.fill(&mut bytes);
        // Use top 53 bits for f64 mantissa precision
        let val = u64::from_le_bytes(bytes) >> 11;
        val as f64 / (1u64 << 53) as f64
    }

    /// Generate a random f64 in [low, high).
    pub fn gen_range_f64(&mut self, low: f64, high: f64) -> f64 {
        low + self.gen_f64() * (high - low)
    }

    /// Generate a random usize in [0, bound).
    ///
    /// Uses rejection sampling to avoid modulo bias.
    pub fn gen_usize(&mut self, bound: usize) -> usize {
        assert!(bound > 0, "bound must be positive");
        if bound == 1 {
            return 0;
        }
        // Rejection sampling: find the largest multiple of bound
        // that fits in u64, reject values at or above it.
        let limit = u64::MAX - (u64::MAX % bound as u64);
        loop {
            let mut bytes = [0u8; 8];
            self.fill(&mut bytes);
            let val = u64::from_le_bytes(bytes);
            if val < limit {
                return (val % bound as u64) as usize;
            }
            // Reject and retry (probability < 1/bound, usually negligible)
        }
    }

    /// Returns the seed (for serialization/replay).
    pub fn seed(&self) -> &[u8; 32] {
        &self.seed
    }
}

impl Drop for DeterministicRng {
    fn drop(&mut self) {
        self.seed.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_random_produces_nonzero_bytes() {
        let mut buf = [0u8; 64];
        fill_random(&mut buf).unwrap();
        // Probability of all 64 bytes being zero: 2^(-512)
        assert!(buf.iter().any(|&b| b != 0));
    }

    #[test]
    fn deterministic_rng_is_reproducible() {
        let seed = [42u8; 32];
        let mut rng1 = DeterministicRng::from_seed(seed);
        let mut rng2 = DeterministicRng::from_seed(seed);
        let mut buf1 = [0u8; 256];
        let mut buf2 = [0u8; 256];
        rng1.fill(&mut buf1);
        rng2.fill(&mut buf2);
        assert_eq!(buf1, buf2);
    }

    #[test]
    fn deterministic_rng_different_seeds_differ() {
        let mut rng1 = DeterministicRng::from_seed([1u8; 32]);
        let mut rng2 = DeterministicRng::from_seed([2u8; 32]);
        let mut buf1 = [0u8; 32];
        let mut buf2 = [0u8; 32];
        rng1.fill(&mut buf1);
        rng2.fill(&mut buf2);
        assert_ne!(buf1, buf2);
    }

    #[test]
    fn gen_f64_in_range() {
        let mut rng = DeterministicRng::from_seed([7u8; 32]);
        for _ in 0..1000 {
            let v = rng.gen_f64();
            assert!((0.0..1.0).contains(&v));
        }
    }

    #[test]
    fn gen_range_f64_respects_bounds() {
        let mut rng = DeterministicRng::from_seed([13u8; 32]);
        for _ in 0..1000 {
            let v = rng.gen_range_f64(-5.0, 5.0);
            assert!((-5.0..5.0).contains(&v));
        }
    }
}
