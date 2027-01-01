//! # Snapshot - State Capture and Rollback
//!
//! Snapshots capture the full ME state at a point in time.
//! They are created by the MUMMU operation and used by
//! GISHNUMUNAB (rollback) to restore a previous state.
//!
//! Rollback respects nam-tar barriers: you cannot rollback
//! past a NamTar, Crystal, CryptoMigration, ForkPoint, or
//! Death decree. These are permanent decision points.
//!
//! ## Snapshot Format
//!
//! Snapshots are serialized with MessagePack and stored as
//! files alongside the WAL segments. They are referenced by
//! a SnapshotMarker decree in the WAL chain.
//!
//! A snapshot contains:
//! - The sequence number at which it was taken
//! - The BLAKE3 hash of the decree at that sequence
//! - The complete ME state (key-value pairs)
//! - The Crystal retention spec (if this is a Crystal snapshot)
//! - Metadata (timestamp, holder, spec version)

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Serialize, Deserialize};
use nammu::hash::{self, Hash};

use crate::error::{ApsuError, ApsuResult};

/// Unique identifier for a snapshot.
pub type SnapshotId = [u8; 16];

/// Crystal retention specification (from v4.1 amendment).
///
/// Every Crystal self-documents what it preserved and what it lost.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionSpec {
    /// ME state: always LOSSLESS.
    pub me_state: RetentionLevel,
    /// Time granularity for ME value history.
    /// Default: 86400 seconds (1 day).
    pub me_lineage_resolution_secs: u64,
    /// Spatial resolution per ME dimension for exploration atlas.
    /// Default: 0.01 (1% of each ME's domain range).
    pub atlas_resolution: f64,
    /// Classification accuracy for learned Annuna boundary.
    /// Default: 0.95 (95%).
    pub annuna_boundary_accuracy: f64,
    /// How much detail about dead configurations is kept.
    pub graveyard_detail: GraveyardDetail,
}

/// Retention level for a data category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RetentionLevel {
    /// No information loss.
    Lossless,
    /// Compressed with quantified loss bounds.
    Lossy,
}

/// Detail level for graveyard (dead configuration) records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GraveyardDetail {
    /// Every dead config preserved (large).
    Full,
    /// Aggregate stats per Annuna judge (medium).
    Summary,
    /// Only total death count per region (small).
    Count,
}

impl Default for RetentionSpec {
    fn default() -> Self {
        Self {
            me_state: RetentionLevel::Lossless,
            me_lineage_resolution_secs: 86400,
            atlas_resolution: 0.01,
            annuna_boundary_accuracy: 0.95,
            graveyard_detail: GraveyardDetail::Summary,
        }
    }
}

/// A single ME value in a snapshot.
///
/// ME values are polymorphic (integer, float, boolean, enum, string).
/// This enum captures all supported types.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MeValue {
    /// Integer value.
    Integer(i64),
    /// Floating point value.
    Float(f64),
    /// Boolean value.
    Boolean(bool),
    /// Enumeration value (stored as string identifier).
    Enum(String),
    /// Raw bytes (for opaque payloads).
    Bytes(Vec<u8>),
}

/// A complete state snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    /// Unique snapshot identifier.
    pub id: SnapshotId,
    /// The decree sequence number at which this snapshot was taken.
    pub at_sequence: u64,
    /// BLAKE3 hash of the decree at at_sequence.
    pub decree_hash: Hash,
    /// Complete ME state: me_id -> value.
    pub me_state: BTreeMap<String, MeValue>,
    /// Specification version at snapshot time.
    pub spec_major: u16,
    /// Minor part of the specification version.
    pub spec_minor: u16,
    /// Timestamp of snapshot creation (unix nanos).
    pub created_at: u64,
    /// Holder public key at snapshot time.
    pub holder_key: [u8; 32],
    /// Whether this is a Crystal (metabolic cycle) snapshot.
    pub is_crystal: bool,
    /// Retention spec (only meaningful for Crystal snapshots).
    pub retention: RetentionSpec,
    /// BLAKE3 hash of the serialized snapshot (self-integrity check).
    /// Computed after all other fields are set, before writing to disk.
    pub self_hash: Option<Hash>,
}

impl Snapshot {
    /// Create a new regular snapshot.
    pub fn new(
        at_sequence: u64,
        decree_hash: Hash,
        me_state: BTreeMap<String, MeValue>,
        holder_key: [u8; 32],
    ) -> ApsuResult<Self> {
        let id: SnapshotId = nammu::entropy::random_bytes()
            .map_err(|_| ApsuError::CryptoError {
                reason: "failed to generate snapshot ID".into(),
            })?;

        let mut snap = Self {
            id,
            at_sequence,
            decree_hash,
            me_state,
            spec_major: nammu::SPEC_MAJOR,
            spec_minor: nammu::SPEC_MINOR,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64,
            holder_key,
            is_crystal: false,
            retention: RetentionSpec::default(),
            self_hash: None,
        };

        snap.compute_self_hash()?;
        Ok(snap)
    }

    /// Create a Crystal snapshot (nam-shub metabolic cycle).
    pub fn new_crystal(
        at_sequence: u64,
        decree_hash: Hash,
        me_state: BTreeMap<String, MeValue>,
        holder_key: [u8; 32],
        retention: RetentionSpec,
    ) -> ApsuResult<Self> {
        let mut snap = Self::new(at_sequence, decree_hash, me_state, holder_key)?;
        snap.is_crystal = true;
        snap.retention = retention;
        snap.compute_self_hash()?;
        Ok(snap)
    }

    /// Compute and set the self-integrity hash.
    fn compute_self_hash(&mut self) -> ApsuResult<()> {
        self.self_hash = None; // Clear before hashing
        let bytes = rmp_serde::to_vec(self)
            .map_err(|e| ApsuError::CodecError {
                reason: format!("snapshot serialization failed: {}", e),
            })?;
        self.self_hash = Some(hash::hash(&bytes));
        Ok(())
    }

    /// Verify the self-integrity hash.
    pub fn verify_integrity(&self) -> ApsuResult<bool> {
        let stored = self.self_hash;
        let mut copy = self.clone();
        copy.self_hash = None;
        let bytes = rmp_serde::to_vec(&copy)
            .map_err(|e| ApsuError::CodecError {
                reason: format!("snapshot serialization failed: {}", e),
            })?;
        let computed = hash::hash(&bytes);
        Ok(stored == Some(computed))
    }

    /// Serialize to bytes (MessagePack).
    pub fn to_bytes(&self) -> ApsuResult<Vec<u8>> {
        rmp_serde::to_vec(self)
            .map_err(|e| ApsuError::CodecError {
                reason: format!("snapshot serialization failed: {}", e),
            })
    }

    /// Deserialize from bytes.
    pub fn from_bytes(data: &[u8]) -> ApsuResult<Self> {
        rmp_serde::from_slice(data)
            .map_err(|e| ApsuError::CodecError {
                reason: format!("snapshot deserialization failed: {}", e),
            })
    }

    /// Save to disk.
    pub fn save(&self, dir: &Path) -> ApsuResult<PathBuf> {
        let filename = format!(
            "snapshot_{:016x}_{}.snap",
            self.at_sequence,
            if self.is_crystal { "crystal" } else { "regular" }
        );
        let path = dir.join(filename);
        let bytes = self.to_bytes()?;
        fs::write(&path, &bytes)?;
        Ok(path)
    }

    /// Load from disk.
    pub fn load(path: &Path) -> ApsuResult<Self> {
        let bytes = fs::read(path)?;
        Self::from_bytes(&bytes)
    }
}

/// Validates that a rollback target respects nam-tar barriers.
///
/// Returns Ok(()) if rollback is allowed, Err if a barrier blocks it.
pub fn validate_rollback(
    target_sequence: u64,
    barriers: &[u64],
) -> ApsuResult<()> {
    // Find the latest barrier that is > target_sequence
    // If any barrier exists between target and current head,
    // rollback is blocked.
    for &barrier in barriers.iter().rev() {
        if barrier > target_sequence {
            return Err(ApsuError::RollbackBarrier {
                barrier_sequence: barrier,
            });
        }
        // Barriers are sorted, so once we're below target, we're done
        if barrier <= target_sequence {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_roundtrip() {
        let mut state = BTreeMap::new();
        state.insert("spatial_dimensions".into(), MeValue::Integer(3));
        state.insert("gravity_coupling".into(), MeValue::Float(5.9e-39));
        state.insert("orbital_stability".into(), MeValue::Boolean(true));
        state.insert("compact_topology".into(), MeValue::Enum("g2_holonomy".into()));

        let snap = Snapshot::new(
            42,
            [0xAA; 32],
            state.clone(),
            [0xBB; 32],
        ).unwrap();

        let bytes = snap.to_bytes().unwrap();
        let restored = Snapshot::from_bytes(&bytes).unwrap();

        assert_eq!(restored.at_sequence, 42);
        assert_eq!(restored.me_state, state);
        assert!(!restored.is_crystal);
    }

    #[test]
    fn snapshot_integrity_check() {
        let snap = Snapshot::new(
            0,
            [0; 32],
            BTreeMap::new(),
            [0; 32],
        ).unwrap();

        assert!(snap.verify_integrity().unwrap());
    }

    #[test]
    fn crystal_snapshot() {
        let retention = RetentionSpec {
            annuna_boundary_accuracy: 0.99,
            graveyard_detail: GraveyardDetail::Full,
            ..Default::default()
        };

        let snap = Snapshot::new_crystal(
            1000,
            [0xCC; 32],
            BTreeMap::new(),
            [0xDD; 32],
            retention,
        ).unwrap();

        assert!(snap.is_crystal);
        assert_eq!(snap.retention.annuna_boundary_accuracy, 0.99);
    }

    #[test]
    fn save_and_load() {
        let tmp = tempfile::TempDir::new().unwrap();
        let snap = Snapshot::new(
            7,
            [0x77; 32],
            BTreeMap::new(),
            [0x88; 32],
        ).unwrap();

        let path = snap.save(tmp.path()).unwrap();
        let loaded = Snapshot::load(&path).unwrap();

        assert_eq!(loaded.at_sequence, 7);
        assert!(loaded.verify_integrity().unwrap());
    }

    #[test]
    fn rollback_allowed_no_barriers() {
        assert!(validate_rollback(5, &[]).is_ok());
    }

    #[test]
    fn rollback_allowed_before_barrier() {
        assert!(validate_rollback(5, &[3]).is_ok());
    }

    #[test]
    fn rollback_blocked_by_barrier() {
        let result = validate_rollback(5, &[3, 8]);
        assert!(result.is_err());
        if let Err(ApsuError::RollbackBarrier { barrier_sequence }) = result {
            assert_eq!(barrier_sequence, 8);
        }
    }

    #[test]
    fn rollback_blocked_by_multiple_barriers() {
        let result = validate_rollback(2, &[3, 5, 8]);
        assert!(result.is_err());
    }
}
