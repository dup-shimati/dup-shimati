package config

import (
	"os"
	"path/filepath"
	"testing"
)

func TestDefaultValues(t *testing.T) {
	cfg := Default()

	if cfg.Tablet.Name != "Tablet of Destinies" {
		t.Errorf("tablet.name = %q, want %q", cfg.Tablet.Name, "Tablet of Destinies")
	}
	if cfg.Tablet.SpecMajor != 1 {
		t.Errorf("tablet.spec_major = %d, want 1", cfg.Tablet.SpecMajor)
	}
	if cfg.Tablet.SpecMinor != 0 {
		t.Errorf("tablet.spec_minor = %d, want 0", cfg.Tablet.SpecMinor)
	}
	if cfg.Storage.WALDir != "./data/wal" {
		t.Errorf("storage.wal_dir = %q, want %q", cfg.Storage.WALDir, "./data/wal")
	}
	if cfg.Storage.SegmentMaxBytes != 64*1024*1024 {
		t.Errorf("storage.segment_max_bytes = %d, want %d", cfg.Storage.SegmentMaxBytes, 64*1024*1024)
	}
	if cfg.Crypto.HashAlgorithm != "blake3" {
		t.Errorf("crypto.hash_algorithm = %q, want %q", cfg.Crypto.HashAlgorithm, "blake3")
	}
	if cfg.Crypto.SignatureAlgorithm != "ed25519" {
		t.Errorf("crypto.signature_algorithm = %q, want %q", cfg.Crypto.SignatureAlgorithm, "ed25519")
	}
	if cfg.Exploration.InitialTemperature != 0.55 {
		t.Errorf("exploration.initial_temperature = %f, want 0.55", cfg.Exploration.InitialTemperature)
	}
	if cfg.Exploration.MaxPopulation != 1000 {
		t.Errorf("exploration.max_population = %d, want 1000", cfg.Exploration.MaxPopulation)
	}
	if !cfg.Logging.RedactSensitive {
		t.Error("logging.redact_sensitive should default to true")
	}
	if cfg.Logging.Level != "info" {
		t.Errorf("logging.level = %q, want %q", cfg.Logging.Level, "info")
	}
	if cfg.TUI.Theme != "default" {
		t.Errorf("tui.theme = %q, want %q", cfg.TUI.Theme, "default")
	}
	if !cfg.TUI.ShowFidelity {
		t.Error("tui.show_fidelity should default to true")
	}
	if cfg.Batch.Mode != "default" {
		t.Errorf("batch.mode = %q, want %q", cfg.Batch.Mode, "default")
	}
}

func TestLoadValidTOML(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "tablet.toml")

	content := `
[tablet]
name = "Test Tablet"
spec_major = 2
spec_minor = 1

[storage]
wal_dir = "/tmp/wal"
segment_max_bytes = 1048576

[batch]
mode = "paranoid"

[crypto]
hash_algorithm = "sha256"
argon2_memory_kb = 131072

[exploration]
initial_temperature = 0.7
melam_target = 0.6

[logging]
level = "debug"
redact_sensitive = false
`
	if err := os.WriteFile(path, []byte(content), 0644); err != nil {
		t.Fatalf("write config: %v", err)
	}

	cfg, err := Load(path)
	if err != nil {
		t.Fatalf("Load failed: %v", err)
	}

	if cfg.Tablet.Name != "Test Tablet" {
		t.Errorf("tablet.name = %q, want %q", cfg.Tablet.Name, "Test Tablet")
	}
	if cfg.Tablet.SpecMajor != 2 {
		t.Errorf("spec_major = %d, want 2", cfg.Tablet.SpecMajor)
	}
	if cfg.Storage.WALDir != "/tmp/wal" {
		t.Errorf("wal_dir = %q, want %q", cfg.Storage.WALDir, "/tmp/wal")
	}
	if cfg.Storage.SegmentMaxBytes != 1048576 {
		t.Errorf("segment_max_bytes = %d, want 1048576", cfg.Storage.SegmentMaxBytes)
	}
	if cfg.Batch.Mode != "paranoid" {
		t.Errorf("batch.mode = %q, want %q", cfg.Batch.Mode, "paranoid")
	}
	if cfg.Exploration.InitialTemperature != 0.7 {
		t.Errorf("initial_temperature = %f, want 0.7", cfg.Exploration.InitialTemperature)
	}
	if cfg.Logging.Level != "debug" {
		t.Errorf("logging.level = %q, want %q", cfg.Logging.Level, "debug")
	}
	if cfg.Logging.RedactSensitive {
		t.Error("logging.redact_sensitive should be false from config")
	}

	// Fields not in the TOML file should retain defaults.
	if cfg.Crypto.SignatureAlgorithm != "ed25519" {
		t.Errorf("unstated crypto.signature_algorithm = %q, want default %q",
			cfg.Crypto.SignatureAlgorithm, "ed25519")
	}
	if cfg.GRPC.MaxMessageBytes != 4*1024*1024 {
		t.Errorf("unstated grpc.max_message_bytes = %d, want default %d",
			cfg.GRPC.MaxMessageBytes, 4*1024*1024)
	}
}

func TestLoadMissingFileReturnsDefaults(t *testing.T) {
	cfg, err := Load("/nonexistent/path/tablet.toml")
	if err != nil {
		t.Fatalf("Load should not fail for missing file: %v", err)
	}
	def := Default()
	if cfg.Tablet.Name != def.Tablet.Name {
		t.Errorf("missing file should return defaults, got name=%q", cfg.Tablet.Name)
	}
}

func TestLoadInvalidTOML(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "bad.toml")
	if err := os.WriteFile(path, []byte("this is not valid [[[ toml"), 0644); err != nil {
		t.Fatal(err)
	}

	_, err := Load(path)
	if err == nil {
		t.Error("expected error for invalid TOML")
	}
}

func TestValidateDefaultsProduceNoWarnings(t *testing.T) {
	cfg := Default()
	warnings := Validate(cfg)
	if len(warnings) != 0 {
		t.Errorf("defaults should produce no warnings, got: %v", warnings)
	}
}

func TestValidateTemperatureOutOfRange(t *testing.T) {
	cfg := Default()
	cfg.Exploration.InitialTemperature = 1.5
	warnings := Validate(cfg)
	found := false
	for _, w := range warnings {
		if containsStr(w, "initial_temperature") {
			found = true
		}
	}
	if !found {
		t.Errorf("expected warning about initial_temperature, got: %v", warnings)
	}
}

func TestValidateNegativeTemperature(t *testing.T) {
	cfg := Default()
	cfg.Exploration.InitialTemperature = -0.1
	warnings := Validate(cfg)
	found := false
	for _, w := range warnings {
		if containsStr(w, "initial_temperature") {
			found = true
		}
	}
	if !found {
		t.Errorf("expected warning about negative temperature, got: %v", warnings)
	}
}

func TestValidateStoragePressureOutOfRange(t *testing.T) {
	cfg := Default()
	cfg.Observation.StoragePressureThreshold = 2.0
	warnings := Validate(cfg)
	found := false
	for _, w := range warnings {
		if containsStr(w, "storage_pressure_threshold") {
			found = true
		}
	}
	if !found {
		t.Errorf("expected warning about storage_pressure_threshold, got: %v", warnings)
	}
}

func TestValidateLowArgon2Memory(t *testing.T) {
	cfg := Default()
	cfg.Crypto.Argon2MemoryKB = 32768 // Below OWASP minimum of 65536.
	warnings := Validate(cfg)
	found := false
	for _, w := range warnings {
		if containsStr(w, "argon2_memory_kb") {
			found = true
		}
	}
	if !found {
		t.Errorf("expected warning about low argon2_memory_kb, got: %v", warnings)
	}
}

func TestValidateExcessivePayload(t *testing.T) {
	cfg := Default()
	cfg.Storage.MaxPayloadBytes = 128 * 1024 * 1024 // 128 MB, exceeds 64 MB limit.
	warnings := Validate(cfg)
	found := false
	for _, w := range warnings {
		if containsStr(w, "max_payload_bytes") {
			found = true
		}
	}
	if !found {
		t.Errorf("expected warning about max_payload_bytes, got: %v", warnings)
	}
}

func TestValidateRedactSensitiveFalse(t *testing.T) {
	cfg := Default()
	cfg.Logging.RedactSensitive = false
	warnings := Validate(cfg)
	found := false
	for _, w := range warnings {
		if containsStr(w, "redact_sensitive") {
			found = true
		}
	}
	if !found {
		t.Errorf("expected warning about redact_sensitive=false, got: %v", warnings)
	}
}

func TestValidateUnrecognizedBatchMode(t *testing.T) {
	cfg := Default()
	cfg.Batch.Mode = "turbo"
	warnings := Validate(cfg)
	found := false
	for _, w := range warnings {
		if containsStr(w, "turbo") {
			found = true
		}
	}
	if !found {
		t.Errorf("expected warning about unrecognized batch mode, got: %v", warnings)
	}
}

func TestValidateRecognizedBatchModes(t *testing.T) {
	for _, mode := range []string{"default", "paranoid", "throughput"} {
		cfg := Default()
		cfg.Batch.Mode = mode
		warnings := Validate(cfg)
		for _, w := range warnings {
			if containsStr(w, "batch.mode") {
				t.Errorf("mode %q should not produce a batch.mode warning: %s", mode, w)
			}
		}
	}
}

func containsStr(s, sub string) bool {
	for i := 0; i <= len(s)-len(sub); i++ {
		if s[i:i+len(sub)] == sub {
			return true
		}
	}
	return false
}
