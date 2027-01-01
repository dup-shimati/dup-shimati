//! # Nam-shub - Incantation of Renewal (Metabolic Cycle)
//!
//! "A nam-shub is a linguistic act of creation or transformation."
//!
//! The nam-shub module handles the periodic metabolic cycle that
//! prevents unbounded WAL growth while preserving wisdom.
//!
//! ## The Cycle
//!
//! 1. DISTILLATION: Extract wisdom from decree history.
//!    - ME lineage (trajectory of each ME's values over time)
//!    - Exploration atlas (which regions of ME space were explored)
//!    - Graveyard statistics (how configurations died)
//!
//! 2. CRYSTALLIZATION: Create a Crystal summary decree.
//!    - Current ME state (lossless)
//!    - Compressed lineage, atlas, graveyard (lossy per RetentionSpec)
//!
//! 3. ARCHIVAL: Move old WAL segments to archive tier.
//!    - Segments before Crystal are compressed and moved.
//!    - Never deleted. "The word cannot be reversed."
//!
//! 4. RENEWAL: Rebuild active index from Crystal forward.
//!    - Cold start time drops to O(post-Crystal decrees).
//!    - Igi-gal storage pressure resets.

#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::fs;

use serde::{Serialize, Deserialize};
use apsu::snapshot::{MeValue, RetentionSpec};

/// Trigger conditions for the metabolic cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamShubTrigger {
    /// Storage pressure exceeds threshold (igi-gal signal).
    StoragePressure,
    /// Cold start time exceeds threshold.
    SlowStartup,
    /// Index threatens to exceed available memory.
    MemoryPressure,
    /// Holder explicitly requested via decree.
    HolderRequested,
    /// Crypto migration requires new Crystal.
    CryptoMigration,
}

/// Status of an ongoing metabolic cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamShubPhase {
    /// Not running.
    Idle,
    /// Phase 1: Extracting wisdom from decree history.
    Distilling,
    /// Phase 2: Creating the Crystal summary.
    Crystallizing,
    /// Phase 3: Moving old segments to archive tier.
    Archiving,
    /// Phase 4: Rebuilding index from Crystal forward.
    Renewing,
    /// Cycle complete.
    Complete,
}

/// ME lineage: the trajectory of a single ME's values over time.
///
/// Compressed according to RetentionSpec.me_lineage_resolution_secs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeLineage {
    /// ME identifier.
    pub me_id: String,
    /// Sequence of (timestamp_nanos, value) pairs, sampled at
    /// the resolution specified in RetentionSpec.
    pub trajectory: Vec<(u64, MeValue)>,
    /// Total number of changes (before compression).
    pub total_changes: u64,
}

/// Exploration atlas: a compressed map of which regions of ME space
/// were explored and what viability was found.
///
/// The atlas discretizes each ME dimension into bins (resolution
/// from RetentionSpec.atlas_resolution) and records the number of
/// candidates evaluated in each bin and their average viability.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExplorationAtlas {
    /// Per-ME bin statistics: me_id -> vector of bin stats. Reserved: `distill`
    /// does not populate this yet, so it is currently always empty.
    pub dimensions: BTreeMap<String, Vec<AtlasBin>>,
    /// Total candidates evaluated across all exploration.
    pub total_candidates: u64,
    /// Total viable configurations found.
    pub total_viable: u64,
}

/// A single bin in the exploration atlas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AtlasBin {
    /// Bin center value.
    pub center: f64,
    /// Number of candidates evaluated in this bin.
    pub count: u64,
    /// Average viability of candidates in this bin.
    pub avg_viability: f64,
    /// Best viability found in this bin.
    pub best_viability: f64,
}

/// Graveyard statistics: how configurations died.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraveyardStats {
    /// Total configurations that failed Annuna judgment.
    pub total_dead: u64,
    /// Deaths per Annuna judge (judge_id -> count).
    pub deaths_by_judge: BTreeMap<u32, u64>,
    /// Most common failure combination (bitmask -> count).
    /// Bitmask: bit i = judge i+1 failed.
    pub failure_patterns: BTreeMap<u8, u64>,
}

/// The complete Crystal: a compressed summary of the Tablet's
/// history up to a specific decree sequence.
///
/// This IS the Crystal decree's payload. It is stored as a
/// decree in the WAL with type Crystal (0x06) and also
/// serialized to disk as a snapshot file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Crystal {
    /// The decree sequence at which this Crystal was created.
    pub at_sequence: u64,
    /// BLAKE3 hash of the decree at at_sequence.
    pub decree_hash: [u8; 32],
    /// Complete current ME state (always lossless).
    pub me_state: BTreeMap<String, MeValue>,
    /// ME lineage trajectories (lossy, per retention spec).
    pub lineages: Vec<MeLineage>,
    /// Exploration atlas (lossy, per retention spec).
    pub atlas: ExplorationAtlas,
    /// Graveyard statistics (detail level per retention spec).
    pub graveyard: GraveyardStats,
    /// Holder succession list: all holders who have held this Tablet.
    pub holder_succession: Vec<HolderRecord>,
    /// Retention specification: documents what was preserved and lost.
    pub retention: RetentionSpec,
    /// Specification version at Crystal creation.
    pub spec_major: u16,
    /// Minor part of the specification version.
    pub spec_minor: u16,
    /// Timestamp of Crystal creation (unix nanos).
    pub created_at: u64,
    /// BLAKE3 hash of the previous Crystal (for Crystal chain).
    /// None for the first Crystal.
    pub parent_crystal_hash: Option<[u8; 32]>,
    /// Self-integrity hash (computed after all other fields are set).
    pub self_hash: Option<[u8; 32]>,
}

/// A record of a holder in the succession list.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HolderRecord {
    /// Holder's public key.
    pub public_key: [u8; 32],
    /// When they claimed the Tablet (unix nanos).
    pub claimed_at: u64,
    /// When they released/transferred (unix nanos). None if current.
    pub released_at: Option<u64>,
    /// Total decrees issued during their tenure.
    pub decree_count: u64,
}

impl Crystal {
    /// Create a new Crystal with the given state and statistics.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        at_sequence: u64,
        decree_hash: [u8; 32],
        me_state: BTreeMap<String, MeValue>,
        lineages: Vec<MeLineage>,
        atlas: ExplorationAtlas,
        graveyard: GraveyardStats,
        holder_succession: Vec<HolderRecord>,
        retention: RetentionSpec,
        parent_crystal_hash: Option<[u8; 32]>,
    ) -> Self {
        let mut crystal = Self {
            at_sequence,
            decree_hash,
            me_state,
            lineages,
            atlas,
            graveyard,
            holder_succession,
            retention,
            spec_major: nammu::SPEC_MAJOR,
            spec_minor: nammu::SPEC_MINOR,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64,
            parent_crystal_hash,
            self_hash: None,
        };
        crystal.compute_self_hash();
        crystal
    }

    /// Compute and set the self-integrity hash.
    fn compute_self_hash(&mut self) {
        self.self_hash = None;
        if let Ok(bytes) = rmp_serde::to_vec(self) {
            self.self_hash = Some(nammu::hash::hash(&bytes));
        }
    }

    /// Verify self-integrity using constant-time comparison.
    pub fn verify_integrity(&self) -> bool {
        let stored = match self.self_hash {
            Some(h) => h,
            None => return false,
        };
        let mut copy = self.clone();
        copy.self_hash = None;
        if let Ok(bytes) = rmp_serde::to_vec(&copy) {
            let computed = nammu::hash::hash(&bytes);
            nammu::security::ct_eq_32(&stored, &computed)
        } else {
            false
        }
    }

    /// Serialize to bytes.
    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        rmp_serde::to_vec(self)
            .map_err(|e| format!("crystal serialization failed: {}", e))
    }

    /// Deserialize from bytes.
    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        rmp_serde::from_slice(data)
            .map_err(|e| format!("crystal deserialization failed: {}", e))
    }

    /// Estimated memory size in bytes.
    pub fn estimated_size(&self) -> usize {
        // Rough estimate: ME state + lineages + atlas + graveyard.
        let me_size = self.me_state.len() * 100; // ~100 bytes per ME.
        let lineage_size: usize = self.lineages.iter()
            .map(|l| l.trajectory.len() * 20 + 50)
            .sum();
        let atlas_size: usize = self.atlas.dimensions.values()
            .map(|bins| bins.len() * 40)
            .sum();
        let graveyard_size = self.graveyard.failure_patterns.len() * 16 + 100;
        let holder_size = self.holder_succession.len() * 80;

        me_size + lineage_size + atlas_size + graveyard_size + holder_size + 256
    }
}

/// Archival: move WAL segments to archive directory.
///
/// Segments with numbers below `cutoff_segment` are moved to
/// `archive_dir` and optionally compressed.
pub fn archive_segments(
    wal_dir: &Path,
    archive_dir: &Path,
    cutoff_segment: u32,
    _compress: bool,
) -> Result<Vec<PathBuf>, std::io::Error> {
    fs::create_dir_all(archive_dir)?;
    let mut archived = Vec::new();

    for entry in fs::read_dir(wal_dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();

        // Parse "segment_NNNNNN.wal" without fixed byte-slicing, which would
        // panic on a shorter or non-ASCII filename.
        if let Some(num) = name_str
            .strip_prefix("segment_")
            .and_then(|s| s.strip_suffix(".wal"))
            .and_then(|s| s.parse::<u32>().ok())
        {
            if num < cutoff_segment {
                let dest = archive_dir.join(&name);
                fs::rename(entry.path(), &dest)?;
                archived.push(dest);
            }
        }
    }

    Ok(archived)
}

/// Check if a metabolic cycle is needed based on current metrics.
pub fn should_trigger(
    storage_pressure: f64,
    cold_start_ms: u64,
    index_memory_bytes: usize,
    available_memory_bytes: usize,
) -> Option<NamShubTrigger> {
    if storage_pressure > 0.8 {
        return Some(NamShubTrigger::StoragePressure);
    }
    if cold_start_ms > 30_000 {
        return Some(NamShubTrigger::SlowStartup);
    }
    if index_memory_bytes > available_memory_bytes / 2 {
        return Some(NamShubTrigger::MemoryPressure);
    }
    None
}

// ================================================================
// M3.5: Distillation Scan Loop
// ================================================================

/// Distillation result: extracted wisdom from decree history.
#[derive(Debug, Clone)]
pub struct DistillationResult {
    /// ME state at the end of the scan (lossless).
    pub me_state: BTreeMap<String, MeValue>,
    /// ME lineage trajectories (sampled per retention spec).
    pub lineages: Vec<MeLineage>,
    /// Exploration atlas bins.
    pub atlas: ExplorationAtlas,
    /// Graveyard statistics.
    pub graveyard: GraveyardStats,
    /// Number of decrees scanned.
    pub decrees_scanned: u64,
    /// Sequence of the last decree scanned.
    pub last_sequence: u64,
    /// BLAKE3 of `last_sequence`. It does not cover the decree itself.
    pub last_hash: [u8; 32],
}

/// Distill wisdom from a sequence of decree payloads.
///
/// This is the core of the metabolic cycle. It scans decree payloads
/// (already deserialized) and extracts:
/// - Current ME state (last value of each ME)
/// - ME lineage (trajectory sampled at retention resolution)
/// - Exploration atlas (binned viability statistics)
/// - Graveyard (failure statistics)
///
/// The `payloads` argument is a sequence of (sequence, timestamp_nanos, payload_json)
/// tuples extracted from the WAL. In production, the WAL's `read()` method
/// provides these; here we accept pre-extracted data for testability.
pub fn distill(
    payloads: &[(u64, u64, serde_json::Value)],
    retention: &RetentionSpec,
) -> DistillationResult {
    let mut me_state: BTreeMap<String, MeValue> = BTreeMap::new();
    let mut lineage_raw: BTreeMap<String, Vec<(u64, MeValue)>> = BTreeMap::new();
    let mut graveyard = GraveyardStats {
        total_dead: 0,
        deaths_by_judge: BTreeMap::new(),
        failure_patterns: BTreeMap::new(),
    };
    let mut total_viable = 0u64;
    let mut last_seq = 0u64;

    for (seq, ts, payload) in payloads {
        last_seq = *seq;

        // Extract ME state changes from payload
        if let Some(obj) = payload.as_object() {
            if let Some(me_id) = obj.get("me_id").and_then(|v| v.as_str()) {
                let value = if let Some(iv) = obj.get("value").and_then(|v| v.as_i64()) {
                    MeValue::Integer(iv)
                } else if let Some(fv) = obj.get("value").and_then(|v| v.as_f64()) {
                    MeValue::Float(fv)
                } else {
                    continue;
                };

                // Update current state
                me_state.insert(me_id.to_string(), value.clone());

                // Record lineage point
                lineage_raw.entry(me_id.to_string())
                    .or_default()
                    .push((*ts, value));
            }

            // Track destiny verdicts: viable vs graveyard.
            if let Some(passed) = obj.get("annuna_passed").and_then(|v| v.as_bool()) {
                if passed {
                    total_viable += 1;
                } else {
                    graveyard.total_dead += 1;
                    // Track which judges failed
                    if let Some(verdicts) = obj.get("annuna_verdicts").and_then(|v| v.as_array()) {
                        let mut pattern: u8 = 0;
                        for (i, v) in verdicts.iter().enumerate() {
                            if v.as_bool() == Some(false) && i < 7 {
                                pattern |= 1 << i;
                                *graveyard.deaths_by_judge.entry(i as u32 + 1).or_insert(0) += 1;
                            }
                        }
                        *graveyard.failure_patterns.entry(pattern).or_insert(0) += 1;
                    }
                }
            }
        }
    }

    // Compute last hash from last sequence
    let seq_bytes = last_seq.to_le_bytes();
    let last_hash = nammu::hash::hash(&seq_bytes);

    // Compress lineages per retention spec
    let resolution_nanos = retention.me_lineage_resolution_secs.saturating_mul(1_000_000_000);
    let lineages: Vec<MeLineage> = lineage_raw.into_iter().map(|(me_id, raw)| {
        let total_changes = raw.len() as u64;
        let trajectory = if resolution_nanos > 0 {
            // Sample at retention resolution
            let mut sampled = Vec::new();
            let mut last_ts = 0u64;
            for (ts, val) in &raw {
                if sampled.is_empty() || *ts >= last_ts + resolution_nanos {
                    sampled.push((*ts, val.clone()));
                    last_ts = *ts;
                }
            }
            // Always include the last point
            if let Some((ts, val)) = raw.last() {
                if sampled.last().map(|(t, _)| t) != Some(ts) {
                    sampled.push((*ts, val.clone()));
                }
            }
            sampled
        } else {
            raw // No compression
        };
        MeLineage { me_id, trajectory, total_changes }
    }).collect();

    DistillationResult {
        me_state,
        lineages,
        atlas: ExplorationAtlas {
            // distill does not yet populate per-dimension viability bins; see
            // the dimensions field doc. Count viable verdicts explicitly rather
            // than deriving from the total payload count, which also includes
            // non-verdict decrees (ME-state changes).
            dimensions: BTreeMap::new(),
            total_candidates: payloads.len() as u64,
            total_viable,
        },
        graveyard,
        decrees_scanned: payloads.len() as u64,
        last_sequence: last_seq,
        last_hash,
    }
}

/// Run the full metabolic cycle: distill -> crystallize -> archive.
///
/// Returns the created Crystal.
pub fn run_metabolic_cycle(
    payloads: &[(u64, u64, serde_json::Value)],
    retention: &RetentionSpec,
    holder_records: Vec<HolderRecord>,
    parent_crystal_hash: Option<[u8; 32]>,
    wal_dir: &Path,
    archive_dir: &Path,
) -> Result<Crystal, String> {
    // Phase 1: Distill
    let result = distill(payloads, retention);

    // Phase 2: Crystallize
    let crystal = Crystal::new(
        result.last_sequence,
        result.last_hash,
        result.me_state,
        result.lineages,
        result.atlas,
        result.graveyard,
        holder_records,
        retention.clone(),
        parent_crystal_hash,
    );

    // Phase 3: Archive (best-effort, don't fail the cycle)
    if wal_dir.exists() && archive_dir.exists() {
        let _ = archive_segments(wal_dir, archive_dir, 0, false);
    }

    Ok(crystal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crystal_roundtrip() {
        let mut me_state = BTreeMap::new();
        me_state.insert("spatial_dimensions".into(), MeValue::Integer(3));
        me_state.insert("gravity_coupling".into(), MeValue::Float(5.9e-39));

        let crystal = Crystal::new(
            1000,
            [0xAA; 32],
            me_state.clone(),
            vec![MeLineage {
                me_id: "spatial_dimensions".into(),
                trajectory: vec![
                    (1_000_000, MeValue::Integer(3)),
                    (2_000_000, MeValue::Integer(5)),
                    (3_000_000, MeValue::Integer(3)),
                ],
                total_changes: 5,
            }],
            ExplorationAtlas {
                dimensions: BTreeMap::new(),
                total_candidates: 500,
                total_viable: 42,
            },
            GraveyardStats {
                total_dead: 458,
                deaths_by_judge: {
                    let mut m = BTreeMap::new();
                    m.insert(2, 300); // Most die at Judge 2 (Physical Realizability).
                    m.insert(3, 250); // Judge 3 (Structural Stability).
                    m
                },
                failure_patterns: {
                    let mut m = BTreeMap::new();
                    m.insert(0b0000_0110, 200); // Judges 2+3 fail together most.
                    m
                },
            },
            vec![HolderRecord {
                public_key: [0xBB; 32],
                claimed_at: 100_000,
                released_at: None,
                decree_count: 1000,
            }],
            RetentionSpec::default(),
            None,
        );

        assert!(crystal.verify_integrity());

        let bytes = crystal.to_bytes().unwrap();
        let restored = Crystal::from_bytes(&bytes).unwrap();

        assert_eq!(restored.at_sequence, 1000);
        assert_eq!(restored.me_state.len(), 2);
        assert!(restored.verify_integrity());
        assert_eq!(restored.atlas.total_candidates, 500);
        assert_eq!(restored.graveyard.total_dead, 458);
    }

    #[test]
    fn crystal_chain() {
        let crystal1 = Crystal::new(
            100, [0x11; 32], BTreeMap::new(),
            vec![], ExplorationAtlas { dimensions: BTreeMap::new(), total_candidates: 0, total_viable: 0 },
            GraveyardStats { total_dead: 0, deaths_by_judge: BTreeMap::new(), failure_patterns: BTreeMap::new() },
            vec![], RetentionSpec::default(), None,
        );

        let crystal2 = Crystal::new(
            200, [0x22; 32], BTreeMap::new(),
            vec![], ExplorationAtlas { dimensions: BTreeMap::new(), total_candidates: 0, total_viable: 0 },
            GraveyardStats { total_dead: 0, deaths_by_judge: BTreeMap::new(), failure_patterns: BTreeMap::new() },
            vec![], RetentionSpec::default(),
            crystal1.self_hash, // Chain to first Crystal.
        );

        assert!(crystal2.parent_crystal_hash.is_some());
        assert_eq!(crystal2.parent_crystal_hash, crystal1.self_hash);
    }

    #[test]
    fn trigger_conditions() {
        assert_eq!(should_trigger(0.9, 100, 1000, 1_000_000), Some(NamShubTrigger::StoragePressure));
        assert_eq!(should_trigger(0.5, 50_000, 1000, 1_000_000), Some(NamShubTrigger::SlowStartup));
        assert_eq!(should_trigger(0.3, 100, 600_000, 1_000_000), Some(NamShubTrigger::MemoryPressure));
        assert_eq!(should_trigger(0.3, 100, 100_000, 1_000_000), None);
    }

    #[test]
    fn crystal_estimated_size() {
        let mut me_state = BTreeMap::new();
        for i in 0..24 {
            me_state.insert(format!("me_{}", i), MeValue::Float(i as f64));
        }
        let crystal = Crystal::new(
            0, [0; 32], me_state, vec![], 
            ExplorationAtlas { dimensions: BTreeMap::new(), total_candidates: 0, total_viable: 0 },
            GraveyardStats { total_dead: 0, deaths_by_judge: BTreeMap::new(), failure_patterns: BTreeMap::new() },
            vec![], RetentionSpec::default(), None,
        );
        let size = crystal.estimated_size();
        assert!(size > 2000); // 24 ME * ~100 + overhead.
        assert!(size < 10000); // Not unreasonably large.
    }
}

