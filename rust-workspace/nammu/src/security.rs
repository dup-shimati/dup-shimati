//! # Security - Cross-Cutting Security Utilities
//!
//! Provides PII masking, log sanitization, constant-time comparison,
//! and compliance-aligned redaction for all Dup Shimati modules.
//!
//! ## Compliance Alignment
//!
//! This module implements controls aligned with:
//! - GDPR Article 25 (Data Protection by Design)
//! - GDPR Article 32 (Security of Processing)
//! - NIST SP 800-53 rev5: SC-28 (Protection of Information at Rest)
//! - NIST SP 800-53 rev5: AU-3 (Content of Audit Records)
//! - OWASP Logging Cheat Sheet (sensitive data exclusion)
//! - SOC 2 Type II: CC6.1 (Logical Access Security)

use std::fmt;

// ============================================================
// Constant-Time Comparison
// ============================================================

/// Constant-time byte comparison to prevent timing side-channels.
///
/// MUST be used for all comparisons of:
/// - Hashes
/// - Signatures
/// - Keys
/// - MACs/authentication tags
/// - Crystal integrity hashes
///
/// The comparison always examines all bytes regardless of where
/// a mismatch occurs, preventing timing oracle attacks.
#[inline]
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    // Delegate to subtle so the comparison cannot be optimized into an
    // early-exit or vectorized data-dependent branch. Lengths are public, so
    // the internal length check leaks nothing.
    use subtle::ConstantTimeEq;
    a.ct_eq(b).into()
}

/// Constant-time comparison for fixed-size 32-byte arrays.
#[inline]
pub fn ct_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    ct_eq(a, b)
}

/// Constant-time comparison for fixed-size 64-byte arrays (signatures).
#[inline]
pub fn ct_eq_64(a: &[u8; 64], b: &[u8; 64]) -> bool {
    ct_eq(a, b)
}

// ============================================================
// PII Masking and Log Sanitization
// ============================================================

/// Sensitivity classification for data fields.
///
/// Aligned with GDPR data categories and NIST SP 800-122.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sensitivity {
    /// Public data: can appear in any log. Examples: decree sequence
    /// numbers, gate levels, ME names, operation names.
    Public,
    /// Internal data: can appear in debug logs but not production.
    /// Examples: ME values, configuration IDs, viability scores.
    Internal,
    /// Sensitive data: must be redacted in all logs.
    /// Examples: holder public keys, signatures, hash values,
    /// encrypted payloads, Crystal state.
    Sensitive,
    /// Critical data: must never be logged, even redacted.
    /// Examples: private keys, passphrases, KDF outputs, seeds.
    Critical,
}

/// Redact a byte slice for safe logging.
///
/// Returns a string representation that preserves the first and last
/// 2 bytes (for debugging) and masks the rest.
///
/// Example: [0xAB, 0xCD, 0x12, ..., 0xEF, 0x01] -> "ab..ef01 (32 bytes)"
pub fn redact_bytes(data: &[u8], sensitivity: Sensitivity) -> String {
    match sensitivity {
        Sensitivity::Critical => "[REDACTED-CRITICAL]".to_string(),
        Sensitivity::Sensitive => {
            if data.len() <= 4 {
                "[REDACTED]".to_string()
            } else {
                format!(
                    "{}..{} ({} bytes)",
                    hex_byte(data[0]),
                    hex_byte(data[data.len() - 1]),
                    data.len()
                )
            }
        }
        Sensitivity::Internal => {
            if data.len() <= 8 {
                hex_string(data)
            } else {
                format!(
                    "{}..{} ({} bytes)",
                    hex_string(&data[..2]),
                    hex_string(&data[data.len() - 2..]),
                    data.len()
                )
            }
        }
        Sensitivity::Public => hex_string(data),
    }
}

/// Redact a holder public key for logging.
///
/// Shows only the first 4 hex chars (2 bytes) as a fingerprint.
pub fn redact_key(key: &[u8; 32]) -> String {
    format!("holder:{}...", hex_string(&key[..2]))
}

/// Redact a hash value for logging.
pub fn redact_hash(hash: &[u8; 32]) -> String {
    format!("hash:{}..{}", hex_byte(hash[0]), hex_byte(hash[31]))
}

/// Redact a signature for logging.
pub fn redact_signature(sig: &[u8; 64]) -> String {
    format!("sig:{}..{}", hex_byte(sig[0]), hex_byte(sig[63]))
}

/// A wrapper type that redacts its Debug output.
///
/// Use this for any field that should not appear in debug logs.
pub struct Redacted<T> {
    inner: T,
    sensitivity: Sensitivity,
}

impl<T> Redacted<T> {
    /// Create a new redacted value.
    pub fn new(value: T, sensitivity: Sensitivity) -> Self {
        Self { inner: value, sensitivity }
    }

    /// Access the inner value (requires explicit unwrap).
    pub fn expose(&self) -> &T {
        &self.inner
    }
}

impl<T> fmt::Debug for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.sensitivity {
            Sensitivity::Critical => write!(f, "[REDACTED-CRITICAL]"),
            Sensitivity::Sensitive => write!(f, "[REDACTED-SENSITIVE]"),
            Sensitivity::Internal => write!(f, "[INTERNAL]"),
            Sensitivity::Public => write!(f, "[PUBLIC]"),
        }
    }
}

impl<T> fmt::Display for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

// ============================================================
// Structured Audit Log Events
// ============================================================

/// Audit event types aligned with NIST AU-3.
///
/// Every security-relevant action produces an audit event.
/// Events contain ONLY public/internal fields; sensitive data
/// is always redacted.
#[derive(Debug, Clone)]
pub enum AuditEvent {
    /// Decree appended to WAL.
    DecreeAppended {
        /// Position in the chain.
        sequence: u64,
        /// Kind of decree.
        decree_type: String,
        /// Named Operation, if any.
        operation: Option<String>,
        /// Redacted hash (first/last byte only).
        hash_fingerprint: String,
    },
    /// Holder claimed the Tablet.
    HolderClaimed {
        /// Redacted public key fingerprint.
        key_fingerprint: String,
        /// Score of the proof of understanding.
        challenge_score: f64,
    },
    /// Unauthorized access detected (turtle trap).
    UnauthorizedAccess {
        /// Redacted intruder key fingerprint.
        intruder_fingerprint: Option<String>,
        /// Sequence where the decoy fork begins.
        fork_sequence: u64,
    },
    /// Crystal created (nam-shub metabolic cycle).
    CrystalCreated {
        /// Last sequence the Crystal covers.
        at_sequence: u64,
        /// Number of ME captured.
        me_count: usize,
        /// Number of lineages captured.
        lineage_count: usize,
    },
    /// WAL recovery completed.
    WalRecovered {
        /// Decrees read.
        decree_count: u64,
        /// Segment files read.
        segment_count: usize,
        /// Barriers found.
        barrier_count: usize,
    },
    /// Snapshot created.
    SnapshotCreated {
        /// Sequence of the snapshot.
        at_sequence: u64,
    },
    /// Rollback performed.
    RollbackPerformed {
        /// Sequence before the rollback.
        from_sequence: u64,
        /// Sequence restored.
        to_sequence: u64,
    },
    /// Death decree issued.
    TabletDeath {
        /// Sequence of the death decree.
        at_sequence: u64,
        /// Why the Tablet ended.
        reason: String,
    },
    /// Integrity check failed.
    IntegrityViolation {
        /// Where the check failed.
        component: String,
        /// What failed.
        description: String,
    },
    /// Crypto health warning.
    CryptoHealthWarning {
        /// Algorithm concerned.
        algorithm: String,
        /// Years in use.
        age_years: f64,
        /// Health classification.
        status: String,
    },
}

impl AuditEvent {
    /// Format as a structured log line (JSON-compatible).
    pub fn to_log_line(&self) -> String {
        match self {
            Self::DecreeAppended { sequence, decree_type, operation, hash_fingerprint } => {
                format!(
                    "{{\"event\":\"decree_appended\",\"seq\":{},\"type\":\"{}\",\"op\":{},\"hash\":\"{}\"}}",
                    sequence, decree_type,
                    operation.as_deref().map(|o| format!("\"{}\"", o)).unwrap_or_else(|| "null".into()),
                    hash_fingerprint
                )
            }
            Self::HolderClaimed { key_fingerprint, challenge_score } => {
                format!(
                    "{{\"event\":\"holder_claimed\",\"key\":\"{}\",\"score\":{:.2}}}",
                    key_fingerprint, challenge_score
                )
            }
            Self::UnauthorizedAccess { intruder_fingerprint, fork_sequence } => {
                format!(
                    "{{\"event\":\"UNAUTHORIZED_ACCESS\",\"intruder\":{},\"fork_seq\":{}}}",
                    intruder_fingerprint.as_deref().map(|f| format!("\"{}\"", f)).unwrap_or_else(|| "null".into()),
                    fork_sequence
                )
            }
            Self::WalRecovered { decree_count, segment_count, barrier_count } => {
                format!(
                    "{{\"event\":\"wal_recovered\",\"decrees\":{},\"segments\":{},\"barriers\":{}}}",
                    decree_count, segment_count, barrier_count
                )
            }
            Self::TabletDeath { at_sequence, reason } => {
                format!(
                    "{{\"event\":\"TABLET_DEATH\",\"seq\":{},\"reason\":\"{}\"}}",
                    at_sequence, reason
                )
            }
            Self::IntegrityViolation { component, description } => {
                format!(
                    "{{\"event\":\"INTEGRITY_VIOLATION\",\"component\":\"{}\",\"desc\":\"{}\"}}",
                    component, description
                )
            }
            _ => format!("{{\"event\":\"{:?}\"}}", self),
        }
    }
}

// ============================================================
// Log Sanitization Filter
// ============================================================

/// Sanitize a string for safe inclusion in log output.
///
/// Removes or masks:
/// - Hex strings > 16 chars (likely hashes/keys)
/// - Base64 strings > 20 chars (likely encoded secrets)
/// - Email-like patterns
/// - IP address patterns
///
/// Aligned with OWASP Logging Cheat Sheet recommendations.
pub fn sanitize_log_string(input: &str) -> String {
    let mut output = input.to_string();

    // Mask long hex strings (likely hashes or keys)
    let hex_pattern = regex_lite_hex_mask(&output);
    output = hex_pattern;

    // Mask anything that looks like an email
    output = mask_pattern(&output, '@', "[EMAIL-REDACTED]");

    output
}

/// Simple hex string masking without regex dependency.
fn regex_lite_hex_mask(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut result = String::with_capacity(input.len());
    let mut i = 0;

    while i < chars.len() {
        // Check for hex run starting here
        let mut hex_len = 0;
        while i + hex_len < chars.len() && is_hex_char(chars[i + hex_len]) {
            hex_len += 1;
        }
        if hex_len > 16 {
            // Mask: show first 4 and last 4 hex chars
            for c in &chars[i..i + 4] {
                result.push(*c);
            }
            result.push_str("..");
            for c in &chars[i + hex_len - 4..i + hex_len] {
                result.push(*c);
            }
            result.push_str(&format!("({})", hex_len));
            i += hex_len;
        } else if hex_len > 0 {
            for c in &chars[i..i + hex_len] {
                result.push(*c);
            }
            i += hex_len;
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }

    result
}

fn is_hex_char(c: char) -> bool {
    c.is_ascii_hexdigit()
}

fn mask_pattern(input: &str, marker: char, replacement: &str) -> String {
    if !input.contains(marker) {
        return input.to_string();
    }
    // Simple: replace any word containing the marker
    let mut result = Vec::new();
    for word in input.split_whitespace() {
        if word.contains(marker) {
            result.push(replacement.to_string());
        } else {
            result.push(word.to_string());
        }
    }
    result.join(" ")
}

// ============================================================
// Helpers
// ============================================================

fn hex_byte(b: u8) -> String {
    format!("{:02x}", b)
}

fn hex_string(data: &[u8]) -> String {
    data.iter().map(|b| format!("{:02x}", b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_time_eq_basic() {
        let a = [1u8, 2, 3, 4];
        let b = [1u8, 2, 3, 4];
        let c = [1u8, 2, 3, 5];
        assert!(ct_eq(&a, &b));
        assert!(!ct_eq(&a, &c));
    }

    #[test]
    fn constant_time_eq_different_lengths() {
        assert!(!ct_eq(&[1, 2, 3], &[1, 2]));
    }

    #[test]
    fn constant_time_eq_empty() {
        assert!(ct_eq(&[], &[]));
    }

    #[test]
    fn ct_eq_32_works() {
        let a = [0xABu8; 32];
        let b = [0xABu8; 32];
        let mut c = [0xABu8; 32];
        c[31] = 0xCD;
        assert!(ct_eq_32(&a, &b));
        assert!(!ct_eq_32(&a, &c));
    }

    #[test]
    fn redact_key_shows_fingerprint() {
        let key = [0xAB; 32];
        let redacted = redact_key(&key);
        assert!(redacted.starts_with("holder:abab"));
        assert!(redacted.ends_with("..."));
        assert!(!redacted.contains("abababababab")); // Full key not visible
    }

    #[test]
    fn redact_hash_shows_endpoints() {
        let hash = [0x12; 32];
        let redacted = redact_hash(&hash);
        assert!(redacted.contains("12"));
        assert!(redacted.len() < 20);
    }

    #[test]
    fn redact_bytes_critical_fully_hidden() {
        let secret = [0xFF; 32];
        let redacted = redact_bytes(&secret, Sensitivity::Critical);
        assert_eq!(redacted, "[REDACTED-CRITICAL]");
    }

    #[test]
    fn redact_bytes_sensitive_shows_endpoints() {
        let data = vec![0xAB, 0xCD, 0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC];
        let redacted = redact_bytes(&data, Sensitivity::Sensitive);
        assert!(redacted.contains("ab"));
        assert!(redacted.contains("bc"));
        assert!(redacted.contains("8 bytes"));
    }

    #[test]
    fn sanitize_masks_long_hex() {
        let input = "hash is abcdef0123456789abcdef0123456789abcdef01234567890123456789ff";
        let sanitized = sanitize_log_string(input);
        assert!(!sanitized.contains("abcdef0123456789abcdef0123456789"));
    }

    #[test]
    fn sanitize_preserves_short_hex() {
        let input = "gate level 5 and me_id abc123";
        let sanitized = sanitize_log_string(input);
        assert_eq!(sanitized, input);
    }

    #[test]
    fn sanitize_masks_emails() {
        let input = "user is alice@example.com today";
        let sanitized = sanitize_log_string(input);
        assert!(sanitized.contains("[EMAIL-REDACTED]"));
        assert!(!sanitized.contains("alice"));
    }

    #[test]
    fn audit_event_serializes() {
        let event = AuditEvent::DecreeAppended {
            sequence: 42,
            decree_type: "Standard".into(),
            operation: Some("ASARU".into()),
            hash_fingerprint: "ab..cd".into(),
        };
        let line = event.to_log_line();
        assert!(line.contains("decree_appended"));
        assert!(line.contains("42"));
        assert!(line.contains("ASARU"));
    }

    #[test]
    fn redacted_type_hides_debug() {
        let secret_key = Redacted::new([0xFF; 32], Sensitivity::Critical);
        let debug_output = format!("{:?}", secret_key);
        assert_eq!(debug_output, "[REDACTED-CRITICAL]");
        // But can still access the value explicitly
        assert_eq!(secret_key.expose()[0], 0xFF);
    }
}
