// Package config loads and validates the tablet.toml configuration.
//
// Usage:
//
//	cfg, err := config.Load("tablet.toml")
//	if err != nil { ... }
//	warnings := config.Validate(cfg)
package config

import (
	"fmt"
	"os"
	"path/filepath"

	"github.com/BurntSushi/toml"
)

// TabletConfig is the top-level configuration.
type TabletConfig struct {
	Tablet      TabletSection      `toml:"tablet"`
	Storage     StorageSection     `toml:"storage"`
	Batch       BatchSection       `toml:"batch"`
	Holder      HolderSection      `toml:"holder"`
	Crypto      CryptoSection      `toml:"crypto"`
	Exploration ExplorationSection `toml:"exploration"`
	Observation ObservationSection `toml:"observation"`
	Logging     LoggingSection     `toml:"logging"`
	GRPC        GRPCSection        `toml:"grpc"`
	TUI         TUISection         `toml:"tui"`
}

type TabletSection struct {
	Name      string `toml:"name"`
	SpecMajor uint16 `toml:"spec_major"`
	SpecMinor uint16 `toml:"spec_minor"`
}

type StorageSection struct {
	WALDir          string `toml:"wal_dir"`
	ArchiveDir      string `toml:"archive_dir"`
	CrystalDir      string `toml:"crystal_dir"`
	SegmentMaxBytes uint64 `toml:"segment_max_bytes"`
	MaxPayloadBytes uint32 `toml:"max_payload_bytes"`
}

type BatchSection struct {
	Mode              string `toml:"mode"`
	MaxBatchSize      int    `toml:"max_batch_size"`
	MaxBatchTimeoutMs int    `toml:"max_batch_timeout_ms"`
}

type HolderSection struct {
	KeyFile              string `toml:"key_file"`
	AbsenceThresholdDays uint64 `toml:"absence_threshold_days"`
}

type CryptoSection struct {
	HashAlgorithm      string `toml:"hash_algorithm"`
	SignatureAlgorithm string `toml:"signature_algorithm"`
	AEADAlgorithm      string `toml:"aead_algorithm"`
	KDFAlgorithm       string `toml:"kdf_algorithm"`
	Argon2MemoryKB     uint32 `toml:"argon2_memory_kb"`
	Argon2Iterations   uint32 `toml:"argon2_iterations"`
	Argon2Parallelism  uint32 `toml:"argon2_parallelism"`
}

type ExplorationSection struct {
	InitialTemperature float64 `toml:"initial_temperature"`
	MeLamTarget        float64 `toml:"melam_target"`
	UCB1Constant       float64 `toml:"ucb1_constant"`
	MaxPopulation      int     `toml:"max_population"`
	MaxBatchCandidates int     `toml:"max_batch_candidates"`
}

type ObservationSection struct {
	HeartbeatIntervalSecs    uint64  `toml:"heartbeat_interval_secs"`
	BreathIntervalSecs       uint64  `toml:"breath_interval_secs"`
	DreamIntervalHours       uint64  `toml:"dream_interval_hours"`
	StoragePressureThreshold float64 `toml:"storage_pressure_threshold"`
	ColdStartThresholdMs     uint64  `toml:"cold_start_threshold_ms"`
}

type LoggingSection struct {
	Level           string `toml:"level"`
	Format          string `toml:"format"`
	File            string `toml:"file"`
	RedactSensitive bool   `toml:"redact_sensitive"`
}

type GRPCSection struct {
	ListenAddr      string `toml:"listen_addr"`
	MaxMessageBytes uint32 `toml:"max_message_bytes"`
}

type TUISection struct {
	Theme        string `toml:"theme"`
	ShowFidelity bool   `toml:"show_fidelity"`
	DefaultGate  uint8  `toml:"default_gate"`
}

// Default returns a configuration with all default values.
func Default() *TabletConfig {
	return &TabletConfig{
		Tablet: TabletSection{
			Name: "Tablet of Destinies", SpecMajor: 1, SpecMinor: 0,
		},
		Storage: StorageSection{
			WALDir: "./data/wal", ArchiveDir: "./data/archive",
			CrystalDir:      "./data/crystals",
			SegmentMaxBytes: 64 * 1024 * 1024, MaxPayloadBytes: 16 * 1024 * 1024,
		},
		Batch: BatchSection{Mode: "default"},
		Holder: HolderSection{
			KeyFile: "./data/holder.key", AbsenceThresholdDays: 90,
		},
		Crypto: CryptoSection{
			HashAlgorithm: "blake3", SignatureAlgorithm: "ed25519",
			AEADAlgorithm: "xchacha20-poly1305", KDFAlgorithm: "argon2id",
			Argon2MemoryKB: 131072, Argon2Iterations: 3, Argon2Parallelism: 4,
		},
		Exploration: ExplorationSection{
			InitialTemperature: 0.55, MeLamTarget: 0.55, UCB1Constant: 1.414,
			MaxPopulation: 1000, MaxBatchCandidates: 100,
		},
		Observation: ObservationSection{
			HeartbeatIntervalSecs: 60, BreathIntervalSecs: 900,
			DreamIntervalHours: 24, StoragePressureThreshold: 0.8,
			ColdStartThresholdMs: 30000,
		},
		Logging: LoggingSection{
			Level: "info", Format: "json", RedactSensitive: true,
		},
		GRPC: GRPCSection{MaxMessageBytes: 4 * 1024 * 1024},
		TUI:  TUISection{Theme: "default", ShowFidelity: true, DefaultGate: 0},
	}
}

// Load reads a TOML config file. Returns defaults if file doesn't exist.
func Load(path string) (*TabletConfig, error) {
	cfg := Default()

	if _, err := os.Stat(path); os.IsNotExist(err) {
		return cfg, nil
	}

	if _, err := toml.DecodeFile(path, cfg); err != nil {
		return nil, fmt.Errorf("parse config %s: %w", path, err)
	}

	return cfg, nil
}

// Validate checks configuration for issues. Returns warnings (not errors).
func Validate(cfg *TabletConfig) []string {
	var w []string

	if cfg.Exploration.InitialTemperature < 0 || cfg.Exploration.InitialTemperature > 1 {
		w = append(w, "exploration.initial_temperature must be in [0.0, 1.0]")
	}
	if cfg.Observation.StoragePressureThreshold < 0 || cfg.Observation.StoragePressureThreshold > 1 {
		w = append(w, "observation.storage_pressure_threshold must be in [0.0, 1.0]")
	}
	if cfg.Crypto.Argon2MemoryKB < 65536 {
		w = append(w, "crypto.argon2_memory_kb below OWASP minimum (65536 KB)")
	}
	if cfg.Storage.MaxPayloadBytes > 64*1024*1024 {
		w = append(w, "storage.max_payload_bytes exceeds 64 MB safety limit")
	}
	if !cfg.Logging.RedactSensitive {
		w = append(w, "WARNING: logging.redact_sensitive=false - PII may appear in logs")
	}
	if cfg.Batch.Mode != "" && cfg.Batch.Mode != "default" &&
		cfg.Batch.Mode != "paranoid" && cfg.Batch.Mode != "throughput" {
		w = append(w, fmt.Sprintf("batch.mode '%s' not recognized (use default/paranoid/throughput)", cfg.Batch.Mode))
	}

	// Ensure directories are resolvable
	for _, dir := range []string{cfg.Storage.WALDir, cfg.Storage.ArchiveDir, cfg.Storage.CrystalDir} {
		if dir != "" {
			abs, err := filepath.Abs(dir)
			if err != nil {
				w = append(w, fmt.Sprintf("cannot resolve path: %s", dir))
			}
			_ = abs
		}
	}

	return w
}
