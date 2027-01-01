//! # Configuration - tablet.toml Parser
//!
//! Loads and validates the Tablet configuration from TOML.
//!
//! The configuration file is optional. If not provided, all
//! defaults from this module are used.
//!
//! No crate in this workspace reads these settings yet. The Go engine parses
//! the file itself.

use std::path::{Path, PathBuf};
use serde::{Serialize, Deserialize};

/// Top-level configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TabletConfig {
    /// `[tablet]`: identity and spec version.
    #[serde(default)]
    pub tablet: TabletSection,
    /// `[storage]`: data directories and size limits.
    #[serde(default)]
    pub storage: StorageSection,
    /// `[batch]`: fsync batching.
    #[serde(default)]
    pub batch: BatchSection,
    /// `[holder]`: key file and dormancy.
    #[serde(default)]
    pub holder: HolderSection,
    /// `[crypto]`: algorithm names and KDF cost.
    #[serde(default)]
    pub crypto: CryptoSection,
    /// `[exploration]`: search parameters.
    #[serde(default)]
    pub exploration: ExplorationSection,
    /// `[observation]`: health check intervals and snapshot triggers.
    #[serde(default)]
    pub observation: ObservationSection,
    /// `[logging]`: level, format and redaction.
    #[serde(default)]
    pub logging: LoggingSection,
    /// `[grpc]`: API socket.
    #[serde(default)]
    pub grpc: GrpcSection,
    /// `[tui]`: terminal interface.
    #[serde(default)]
    pub tui: TuiSection,
}


/// The `[tablet]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabletSection {
    /// Name of this Tablet.
    #[serde(default = "default_tablet_name")]
    pub name: String,
    /// Major specification version.
    #[serde(default = "default_spec_major")]
    pub spec_major: u16,
    /// Minor specification version.
    #[serde(default)]
    pub spec_minor: u16,
}

impl Default for TabletSection {
    fn default() -> Self {
        Self { name: default_tablet_name(), spec_major: 1, spec_minor: 0 }
    }
}

/// The `[storage]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageSection {
    /// Directory of the decree log.
    #[serde(default = "default_wal_dir")]
    pub wal_dir: PathBuf,
    /// Directory for archived log segments.
    #[serde(default = "default_archive_dir")]
    pub archive_dir: PathBuf,
    /// Directory for Crystal snapshots.
    #[serde(default = "default_crystal_dir")]
    pub crystal_dir: PathBuf,
    /// Largest log segment, in bytes.
    #[serde(default = "default_segment_max")]
    pub segment_max_bytes: u64,
    /// Largest decree payload, in bytes.
    #[serde(default = "default_max_payload")]
    pub max_payload_bytes: u32,
}

impl Default for StorageSection {
    fn default() -> Self {
        Self {
            wal_dir: default_wal_dir(),
            archive_dir: default_archive_dir(),
            crystal_dir: default_crystal_dir(),
            segment_max_bytes: default_segment_max(),
            max_payload_bytes: default_max_payload(),
        }
    }
}

/// The `[batch]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchSection {
    /// `default`, `paranoid` or `throughput`.
    #[serde(default = "default_batch_mode")]
    pub mode: String,
    /// Decrees per sync, overriding the mode.
    pub max_batch_size: Option<usize>,
    /// Milliseconds between syncs, overriding the mode.
    pub max_batch_timeout_ms: Option<u64>,
}

impl Default for BatchSection {
    fn default() -> Self {
        Self { mode: default_batch_mode(), max_batch_size: None, max_batch_timeout_ms: None }
    }
}

/// The `[holder]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HolderSection {
    /// Path of the encrypted private key.
    #[serde(default = "default_key_file")]
    pub key_file: PathBuf,
    /// Days of absence before dormancy begins.
    #[serde(default = "default_absence_threshold")]
    pub absence_threshold_days: u64,
}

impl Default for HolderSection {
    fn default() -> Self {
        Self { key_file: default_key_file(), absence_threshold_days: 90 }
    }
}

/// The `[crypto]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CryptoSection {
    /// Hash algorithm name.
    #[serde(default = "default_hash_algo")]
    pub hash_algorithm: String,
    /// Signature algorithm name.
    #[serde(default = "default_sig_algo")]
    pub signature_algorithm: String,
    /// Authenticated encryption algorithm name.
    #[serde(default = "default_aead_algo")]
    pub aead_algorithm: String,
    /// Key derivation algorithm name.
    #[serde(default = "default_kdf_algo")]
    pub kdf_algorithm: String,
    /// Argon2 memory cost, in KiB.
    #[serde(default = "default_argon2_mem")]
    pub argon2_memory_kb: u32,
    /// Argon2 iteration count.
    #[serde(default = "default_argon2_iter")]
    pub argon2_iterations: u32,
    /// Argon2 lane count.
    #[serde(default = "default_argon2_par")]
    pub argon2_parallelism: u32,
}

impl Default for CryptoSection {
    fn default() -> Self {
        Self {
            hash_algorithm: default_hash_algo(),
            signature_algorithm: default_sig_algo(),
            aead_algorithm: default_aead_algo(),
            kdf_algorithm: default_kdf_algo(),
            argon2_memory_kb: 131072,
            argon2_iterations: 3,
            argon2_parallelism: 4,
        }
    }
}

/// The `[exploration]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExplorationSection {
    /// Starting temperature in [0, 1]. 0 explores, 1 exploits.
    #[serde(default = "default_temperature")]
    pub initial_temperature: f64,
    /// Me-lam value to hold.
    #[serde(default = "default_temperature")]
    pub melam_target: f64,
    /// UCB1 exploration constant.
    #[serde(default = "default_ucb1")]
    pub ucb1_constant: f64,
    /// Largest population.
    #[serde(default = "default_pop_size")]
    pub max_population: usize,
    /// Most candidates per batch.
    #[serde(default = "default_batch_cands")]
    pub max_batch_candidates: usize,
}

impl Default for ExplorationSection {
    fn default() -> Self {
        Self {
            initial_temperature: 0.55,
            melam_target: 0.55,
            ucb1_constant: 1.414,
            max_population: 1000,
            max_batch_candidates: 100,
        }
    }
}

/// The `[observation]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservationSection {
    /// Seconds between light health checks.
    #[serde(default = "default_heartbeat")]
    pub heartbeat_interval_secs: u64,
    /// Seconds between fuller checks.
    #[serde(default = "default_breath")]
    pub breath_interval_secs: u64,
    /// Hours between full assessments.
    #[serde(default = "default_dream")]
    pub dream_interval_hours: u64,
    /// Storage use in [0, 1] that triggers a Crystal.
    #[serde(default = "default_storage_pressure")]
    pub storage_pressure_threshold: f64,
    /// Startup time in milliseconds that triggers a Crystal.
    #[serde(default = "default_cold_start")]
    pub cold_start_threshold_ms: u64,
}

impl Default for ObservationSection {
    fn default() -> Self {
        Self {
            heartbeat_interval_secs: 60,
            breath_interval_secs: 900,
            dream_interval_hours: 24,
            storage_pressure_threshold: 0.8,
            cold_start_threshold_ms: 30000,
        }
    }
}

/// The `[logging]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingSection {
    /// `error`, `warn`, `info`, `debug` or `trace`.
    #[serde(default = "default_log_level")]
    pub level: String,
    /// `json` or `pretty`.
    #[serde(default = "default_log_format")]
    pub format: String,
    /// Log file path. Empty means stderr only.
    #[serde(default)]
    pub file: String,
    /// Whether to redact sensitive values.
    #[serde(default = "default_true")]
    pub redact_sensitive: bool,
}

impl Default for LoggingSection {
    fn default() -> Self {
        Self {
            level: "info".into(),
            format: "json".into(),
            file: String::new(),
            redact_sensitive: true,
        }
    }
}

/// The `[grpc]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrpcSection {
    /// Unix socket address of the API. Empty disables it.
    #[serde(default)]
    pub listen_addr: String,
    /// Largest message, in bytes.
    #[serde(default = "default_grpc_max_msg")]
    pub max_message_bytes: u32,
}

impl Default for GrpcSection {
    fn default() -> Self {
        Self { listen_addr: String::new(), max_message_bytes: 4194304 }
    }
}

/// The `[tui]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TuiSection {
    /// Color theme name.
    #[serde(default = "default_theme")]
    pub theme: String,
    /// Whether to show fidelity tags.
    #[serde(default = "default_true")]
    pub show_fidelity: bool,
    /// Gate level at startup.
    #[serde(default)]
    pub default_gate: u8,
}

impl Default for TuiSection {
    fn default() -> Self {
        Self { theme: "default".into(), show_fidelity: true, default_gate: 0 }
    }
}

// Default value functions
fn default_tablet_name() -> String { "Tablet of Destinies".into() }
fn default_spec_major() -> u16 { 1 }
fn default_wal_dir() -> PathBuf { PathBuf::from("./data/wal") }
fn default_archive_dir() -> PathBuf { PathBuf::from("./data/archive") }
fn default_crystal_dir() -> PathBuf { PathBuf::from("./data/crystals") }
fn default_segment_max() -> u64 { 64 * 1024 * 1024 }
fn default_max_payload() -> u32 { 16 * 1024 * 1024 }
fn default_batch_mode() -> String { "default".into() }
fn default_key_file() -> PathBuf { PathBuf::from("./data/holder.key") }
fn default_absence_threshold() -> u64 { 90 }
fn default_hash_algo() -> String { "blake3".into() }
fn default_sig_algo() -> String { "ed25519".into() }
fn default_aead_algo() -> String { "xchacha20-poly1305".into() }
fn default_kdf_algo() -> String { "argon2id".into() }
fn default_argon2_mem() -> u32 { 131072 }
fn default_argon2_iter() -> u32 { 3 }
fn default_argon2_par() -> u32 { 4 }
fn default_temperature() -> f64 { 0.55 }
fn default_ucb1() -> f64 { 1.414 }
fn default_pop_size() -> usize { 1000 }
fn default_batch_cands() -> usize { 100 }
fn default_heartbeat() -> u64 { 60 }
fn default_breath() -> u64 { 900 }
fn default_dream() -> u64 { 24 }
fn default_storage_pressure() -> f64 { 0.8 }
fn default_cold_start() -> u64 { 30000 }
fn default_log_level() -> String { "info".into() }
fn default_log_format() -> String { "json".into() }
fn default_true() -> bool { true }
fn default_grpc_max_msg() -> u32 { 4194304 }
fn default_theme() -> String { "default".into() }

/// Load configuration from a TOML file.
/// If the file doesn't exist, returns defaults.
pub fn load(path: &Path) -> Result<TabletConfig, String> {
    if !path.exists() {
        return Ok(TabletConfig::default());
    }
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read config: {}", e))?;
    toml::from_str(&content)
        .map_err(|e| format!("failed to parse config: {}", e))
}

/// Validate a loaded configuration.
pub fn validate(config: &TabletConfig) -> Vec<String> {
    let mut warnings = Vec::new();

    if config.exploration.initial_temperature < 0.0
        || config.exploration.initial_temperature > 1.0
    {
        warnings.push("exploration.initial_temperature must be in [0.0, 1.0]".into());
    }
    if config.observation.storage_pressure_threshold < 0.0
        || config.observation.storage_pressure_threshold > 1.0
    {
        warnings.push("observation.storage_pressure_threshold must be in [0.0, 1.0]".into());
    }
    if config.crypto.argon2_memory_kb < 65536 {
        warnings.push("crypto.argon2_memory_kb below OWASP minimum (65536 KB)".into());
    }
    if config.storage.max_payload_bytes > 64 * 1024 * 1024 {
        warnings.push("storage.max_payload_bytes exceeds 64 MB safety limit".into());
    }
    if !config.logging.redact_sensitive {
        warnings.push("WARNING: logging.redact_sensitive is false - PII may appear in logs".into());
    }

    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        let config = TabletConfig::default();
        let warnings = validate(&config);
        assert!(warnings.is_empty(), "defaults should be valid: {:?}", warnings);
    }

    #[test]
    fn missing_file_returns_defaults() {
        let config = load(Path::new("/nonexistent/tablet.toml")).unwrap();
        assert_eq!(config.tablet.spec_major, 1);
        assert_eq!(config.storage.max_payload_bytes, 16 * 1024 * 1024);
    }

    #[test]
    fn validation_catches_bad_temperature() {
        let mut config = TabletConfig::default();
        config.exploration.initial_temperature = 5.0;
        let warnings = validate(&config);
        assert!(!warnings.is_empty());
    }

    #[test]
    fn validation_warns_on_low_argon2() {
        let mut config = TabletConfig::default();
        config.crypto.argon2_memory_kb = 1024;
        let warnings = validate(&config);
        assert!(warnings.iter().any(|w| w.contains("OWASP")));
    }

    #[test]
    fn validation_warns_on_unredacted_logs() {
        let mut config = TabletConfig::default();
        config.logging.redact_sensitive = false;
        let warnings = validate(&config);
        assert!(warnings.iter().any(|w| w.contains("PII")));
    }
}
