//! # Authority - Holder Bonding and Turtle Trap
//!
//! "Enki dug a pit and crafted a turtle from the Abzu's own clay.
//! The turtle dragged Ninurta into the pit."
//! - Ninurta and the Turtle
//!
//! Manages single-writer authority: who holds the Tablet, how
//! authority transfers, how unauthorized access is trapped.

#![warn(missing_docs)]

use std::time::{SystemTime, UNIX_EPOCH};

use nammu::sign::{VERIFYING_KEY_LEN, SIGNATURE_LEN};
use nammu::hash;

/// Holder identity and adaptive profile.
///
/// The Tablet bonds to its holder. The profile tracks behavioral
/// patterns and exploration preferences.
///
/// Note: Debug impl redacts public_key to prevent PII leaks in logs.
/// Use `public_key` field directly when the full key is needed.
#[derive(Clone)]
pub struct HolderProfile {
    /// The holder's public key (identity).
    pub public_key: [u8; VERIFYING_KEY_LEN],
    /// When this holder first claimed the Tablet (unix nanos).
    pub claimed_at: u64,
    /// When this holder last issued a decree (unix nanos).
    pub last_active: u64,
    /// Total decrees issued by this holder.
    pub decree_count: u64,
    /// Preferred gate level (most-used during sessions).
    pub preferred_gate: u8,
    /// Most-frequently edited ME identifiers.
    pub me_focus: Vec<String>,
    /// Current exploration temperature preference.
    pub preferred_temperature: f64,
    /// Session count.
    pub session_count: u64,
}

impl std::fmt::Debug for HolderProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HolderProfile")
            .field("public_key", &format!("{}...", hex::encode(&self.public_key[..2])))
            .field("claimed_at", &self.claimed_at)
            .field("last_active", &self.last_active)
            .field("decree_count", &self.decree_count)
            .field("preferred_gate", &self.preferred_gate)
            .field("me_focus", &self.me_focus)
            .field("preferred_temperature", &self.preferred_temperature)
            .field("session_count", &self.session_count)
            .finish()
    }
}

/// Minimal hex encoding for Debug (avoids pulling in hex crate).
mod hex {
    pub fn encode(data: &[u8]) -> String {
        data.iter().map(|b| format!("{:02x}", b)).collect()
    }
}

impl HolderProfile {
    /// Create a new profile for a freshly-claimed holder.
    pub fn new(public_key: [u8; VERIFYING_KEY_LEN]) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;

        Self {
            public_key,
            claimed_at: now,
            last_active: now,
            decree_count: 0,
            preferred_gate: 1,
            me_focus: Vec::new(),
            preferred_temperature: 0.55,
            session_count: 1,
        }
    }

    /// Record a decree issued by this holder.
    pub fn record_decree(&mut self, me_affected: Option<&str>) {
        self.decree_count += 1;
        self.last_active = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;

        if let Some(me_id) = me_affected {
            // Track ME focus (keep top 10 most-edited)
            if let Some(pos) = self.me_focus.iter().position(|m| m == me_id) {
                // Move to front (most-recently-edited)
                let item = self.me_focus.remove(pos);
                self.me_focus.insert(0, item);
            } else {
                self.me_focus.insert(0, me_id.to_string());
                if self.me_focus.len() > 10 {
                    self.me_focus.truncate(10);
                }
            }
        }
    }

    /// Days since last activity.
    pub fn days_since_active(&self) -> u64 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        let elapsed_nanos = now.saturating_sub(self.last_active);
        elapsed_nanos / (86_400 * 1_000_000_000)
    }

    /// Whether this holder should be considered absent.
    pub fn is_absent(&self, threshold_days: u64) -> bool {
        self.days_since_active() > threshold_days
    }
}

/// Authority state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorityState {
    /// A holder is actively present and issuing decrees.
    Active,
    /// Waiting for holder return (< 1 year absent).
    Waiting,
    /// Holder dormant (1-10 years absent).
    Dormant,
    /// No holder; Tablet accepts claims (HEGAL).
    Interregnum,
    /// Tablet is dead.
    Dead,
}

/// Verify that a decree was signed by the current holder.
pub fn verify_holder_decree(
    signable_bytes: &[u8],
    signature: &[u8; SIGNATURE_LEN],
    holder_key: &[u8; VERIFYING_KEY_LEN],
) -> bool {
    nammu::sign::verify_bool(signable_bytes, holder_key, signature)
}

/// Turtle trap state.
///
/// When unauthorized access is detected, the trap activates:
/// a copy-on-write fork of the WAL that looks real but is sandboxed.
#[derive(Debug)]
pub struct TurtleTrap {
    /// Whether the trap is currently active.
    pub active: bool,
    /// The sequence number where the fork occurred.
    pub fork_sequence: Option<u64>,
    /// Public key of the trapped entity (if known).
    pub trapped_key: Option<[u8; VERIFYING_KEY_LEN]>,
    /// Number of operations performed in the trap.
    pub trap_operations: u64,
    /// Timestamp of trap activation.
    pub activated_at: Option<u64>,
}

impl TurtleTrap {
    /// Create a new inactive trap.
    pub fn new() -> Self {
        Self {
            active: false,
            fork_sequence: None,
            trapped_key: None,
            trap_operations: 0,
            activated_at: None,
        }
    }

    /// Activate the trap (ARANUNNA operation).
    pub fn activate(
        &mut self,
        fork_sequence: u64,
        intruder_key: Option<[u8; VERIFYING_KEY_LEN]>,
    ) {
        self.active = true;
        self.fork_sequence = Some(fork_sequence);
        self.trapped_key = intruder_key;
        self.trap_operations = 0;
        self.activated_at = Some(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64
        );
    }

    /// Record an operation within the trap (for forensics).
    pub fn record_operation(&mut self) {
        self.trap_operations += 1;
    }

    /// Deactivate the trap (DUMUDUKU operation).
    pub fn deactivate(&mut self) {
        self.active = false;
    }

    /// Destroy the sandboxed fork (IRKINGU operation).
    pub fn destroy_fork(&mut self) {
        self.active = false;
        self.fork_sequence = None;
        self.trapped_key = None;
        self.trap_operations = 0;
        self.activated_at = None;
    }
}

impl Default for TurtleTrap {
    fn default() -> Self {
        Self::new()
    }
}

/// Generate a proof-of-understanding challenge hash.
///
/// The challenge is derived deterministically from the Crystal hash
/// and the claimant's public key, so different claimants get different
/// challenges and the same claimant always gets the same ones.
pub fn generate_challenge_seed(
    crystal_hash: &[u8; 32],
    claimant_key: &[u8; VERIFYING_KEY_LEN],
) -> [u8; 32] {
    hash::hash_many(&[crystal_hash, claimant_key])
}

#[cfg(test)]
mod tests {
    use super::*;
    use nammu::sign::Keypair;

    #[test]
    fn holder_profile_creation() {
        let kp = Keypair::generate().unwrap();
        let profile = HolderProfile::new(kp.public_key());
        assert_eq!(profile.decree_count, 0);
        assert_eq!(profile.session_count, 1);
        assert_eq!(profile.preferred_gate, 1);
    }

    #[test]
    fn holder_records_decrees() {
        let kp = Keypair::generate().unwrap();
        let mut profile = HolderProfile::new(kp.public_key());

        profile.record_decree(Some("spatial_dimensions"));
        profile.record_decree(Some("gravity_coupling"));
        profile.record_decree(Some("spatial_dimensions")); // repeat

        assert_eq!(profile.decree_count, 3);
        assert_eq!(profile.me_focus[0], "spatial_dimensions");
        assert_eq!(profile.me_focus[1], "gravity_coupling");
        assert_eq!(profile.me_focus.len(), 2); // deduped
    }

    #[test]
    fn turtle_trap_lifecycle() {
        let mut trap = TurtleTrap::new();
        assert!(!trap.active);

        trap.activate(100, Some([0xAA; 32]));
        assert!(trap.active);
        assert_eq!(trap.fork_sequence, Some(100));

        trap.record_operation();
        trap.record_operation();
        assert_eq!(trap.trap_operations, 2);

        trap.destroy_fork();
        assert!(!trap.active);
        assert!(trap.fork_sequence.is_none());
    }

    #[test]
    fn challenge_seed_is_personalized() {
        let crystal_hash = [0xBB; 32];
        let key_a = [1u8; 32];
        let key_b = [2u8; 32];

        let seed_a = generate_challenge_seed(&crystal_hash, &key_a);
        let seed_b = generate_challenge_seed(&crystal_hash, &key_b);

        assert_ne!(seed_a, seed_b);
    }

    #[test]
    fn challenge_seed_is_deterministic() {
        let crystal_hash = [0xCC; 32];
        let key = [7u8; 32];

        let seed1 = generate_challenge_seed(&crystal_hash, &key);
        let seed2 = generate_challenge_seed(&crystal_hash, &key);

        assert_eq!(seed1, seed2);
    }

    #[test]
    fn verify_holder_signature() {
        let kp = Keypair::generate().unwrap();
        let msg = b"test decree content";
        let sig = kp.sign(msg);
        let pk = kp.public_key();

        assert!(verify_holder_decree(msg, &sig, &pk));
        assert!(!verify_holder_decree(b"tampered", &sig, &pk));
    }
}

