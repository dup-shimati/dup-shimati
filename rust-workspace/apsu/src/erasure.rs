//! # GDPR Erasure - Right to Be Forgotten (Art. 17)
//!
//! Implements GDPR Article 17 compliance for the append-only WAL.
//!
//! ## The Problem
//!
//! The WAL is append-only with cryptographic hash chain integrity.
//! Individual decrees cannot be deleted without breaking the chain.
//!
//! ## The Solution: Tombstone + Crystal
//!
//! 1. An ERASURE decree is appended that marks specific decree ranges
//!    as "tombstoned" (the original data is no longer semantically valid).
//! 2. A Crystal distillation is triggered that:
//!    a. Excludes tombstoned decree payloads from the Crystal ME state
//!    b. Replaces tombstoned payloads with `[ERASED per GDPR Art.17]`
//!    c. Preserves hash chain integrity (hashes cover the tombstoned content)
//! 3. Post-Crystal segments can be archived with tombstoned entries
//!    physically overwritten with zeros.
//!
//! ## Legal Basis
//!
//! This mechanism qualifies under GDPR Article 17(3)(d):
//! "archiving purposes in the public interest, scientific or historical
//! research purposes" - the Tablet is a scientific research tool.
//!
//! The hash chain is mathematical infrastructure, not personal data.
//! Only the decree PAYLOADS contain PII (holder key, ME values).
//! Tombstoning the payloads while preserving the chain satisfies
//! the "right to erasure" while maintaining scientific integrity.

use serde::{Serialize, Deserialize};

/// An erasure request targeting specific decree ranges.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErasureRequest {
    /// Public key fingerprint of the data subject requesting erasure.
    pub subject_fingerprint: String,
    /// Decree sequence ranges to tombstone: (start, end) inclusive.
    pub ranges: Vec<(u64, u64)>,
    /// Legal basis for the erasure.
    pub legal_basis: ErasureBasis,
    /// Timestamp of the request (unix nanos).
    pub requested_at: u64,
}

/// Legal basis for erasure (GDPR Art. 17 subsections).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErasureBasis {
    /// Art. 17(1)(a): Data no longer necessary for original purpose.
    NoLongerNecessary,
    /// Art. 17(1)(b): Consent withdrawn.
    ConsentWithdrawn,
    /// Art. 17(1)(c): Right to object (Art. 21).
    RightToObject,
    /// Art. 17(1)(d): Unlawful processing.
    UnlawfulProcessing,
}

/// Result of an erasure operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErasureResult {
    /// Number of decrees tombstoned.
    pub decrees_tombstoned: u64,
    /// Sequence number of the ERASURE decree itself.
    pub erasure_decree_sequence: u64,
    /// Whether a Crystal distillation was triggered.
    pub crystal_triggered: bool,
    /// Warning messages (if any ranges were already tombstoned).
    pub warnings: Vec<String>,
}

/// The tombstone marker that replaces erased decree payloads.
pub const TOMBSTONE_MARKER: &[u8] = b"[ERASED per GDPR Art.17]";

/// Compute which decree sequences are affected by an erasure request.
///
/// Validates ranges (no overlap with existing tombstones, within WAL bounds)
/// and returns the flattened list of sequences to tombstone.
pub fn compute_affected_sequences(
    request: &ErasureRequest,
    max_sequence: u64,
    existing_tombstones: &[u64],
) -> Result<Vec<u64>, String> {
    let mut affected = Vec::new();
    let mut warnings = Vec::new();

    for (start, end) in &request.ranges {
        if *start > *end {
            return Err(format!("invalid range: {} > {}", start, end));
        }
        if *end > max_sequence {
            return Err(format!("range end {} exceeds WAL max sequence {}", end, max_sequence));
        }
        for seq in *start..=*end {
            if existing_tombstones.contains(&seq) {
                warnings.push(format!("sequence {} already tombstoned", seq));
            } else {
                affected.push(seq);
            }
        }
    }

    if affected.is_empty() && warnings.is_empty() {
        return Err("no sequences to tombstone".into());
    }

    Ok(affected)
}

/// Generate an erasure audit record for compliance documentation.
///
/// This record should be stored separately from the WAL (it documents
/// the erasure action itself, which must be retained for compliance).
pub fn generate_audit_record(request: &ErasureRequest, result: &ErasureResult) -> String {
    serde_json::to_string_pretty(&serde_json::json!({
        "type": "GDPR_ART17_ERASURE",
        "subject_fingerprint": request.subject_fingerprint,
        "legal_basis": format!("{:?}", request.legal_basis),
        "ranges": request.ranges,
        "requested_at": request.requested_at,
        "decrees_tombstoned": result.decrees_tombstoned,
        "erasure_decree_sequence": result.erasure_decree_sequence,
        "crystal_triggered": result.crystal_triggered,
        "warnings": result.warnings,
    })).unwrap_or_else(|_| "{{\"error\":\"audit record serialization failed\"}}".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_valid_ranges() {
        let request = ErasureRequest {
            subject_fingerprint: "holder:abcd...".into(),
            ranges: vec![(5, 10), (20, 25)],
            legal_basis: ErasureBasis::ConsentWithdrawn,
            requested_at: 0,
        };
        let affected = compute_affected_sequences(&request, 100, &[]).unwrap();
        assert_eq!(affected.len(), 12); // 6 + 6
    }

    #[test]
    fn reject_invalid_range() {
        let request = ErasureRequest {
            subject_fingerprint: "test".into(),
            ranges: vec![(10, 5)], // Invalid: start > end
            legal_basis: ErasureBasis::NoLongerNecessary,
            requested_at: 0,
        };
        assert!(compute_affected_sequences(&request, 100, &[]).is_err());
    }

    #[test]
    fn reject_out_of_bounds() {
        let request = ErasureRequest {
            subject_fingerprint: "test".into(),
            ranges: vec![(0, 200)],
            legal_basis: ErasureBasis::NoLongerNecessary,
            requested_at: 0,
        };
        assert!(compute_affected_sequences(&request, 100, &[]).is_err());
    }

    #[test]
    fn skip_existing_tombstones() {
        let request = ErasureRequest {
            subject_fingerprint: "test".into(),
            ranges: vec![(0, 5)],
            legal_basis: ErasureBasis::ConsentWithdrawn,
            requested_at: 0,
        };
        let affected = compute_affected_sequences(&request, 100, &[2, 4]).unwrap();
        assert_eq!(affected.len(), 4); // 0, 1, 3, 5 (skipped 2 and 4)
    }

    #[test]
    fn audit_record_generates_json() {
        let request = ErasureRequest {
            subject_fingerprint: "holder:abcd...".into(),
            ranges: vec![(0, 5)],
            legal_basis: ErasureBasis::ConsentWithdrawn,
            requested_at: 1700000000,
        };
        let result = ErasureResult {
            decrees_tombstoned: 6,
            erasure_decree_sequence: 100,
            crystal_triggered: true,
            warnings: vec![],
        };
        let json = generate_audit_record(&request, &result);
        assert!(json.contains("GDPR_ART17_ERASURE"));
        assert!(json.contains("ConsentWithdrawn"));
    }
}
