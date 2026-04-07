// Package logging initializes structured logging for the ME engine.
//
// Uses Go's standard log/slog (Go 1.21+) for structured JSON output
// with configurable level and PII redaction.
package logging

import (
	"io"
	"log/slog"
	"os"
	"strings"
)

// Config for logging initialization.
type Config struct {
	Level           string // "error", "warn", "info", "debug"
	Format          string // "json" or "pretty"
	File            string // Path to log file (empty = stderr only)
	RedactSensitive bool   // Replace sensitive fields in output
}

// Init creates and sets the global slog logger.
func Init(cfg Config) (*slog.Logger, error) {
	level := parseLevel(cfg.Level)

	var writer io.Writer = os.Stderr
	if cfg.File != "" {
		f, err := os.OpenFile(cfg.File, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o600)
		if err != nil {
			return nil, err
		}
		writer = io.MultiWriter(os.Stderr, f)
	}

	opts := &slog.HandlerOptions{
		Level: level,
	}

	if cfg.RedactSensitive {
		opts.ReplaceAttr = redactAttr
	}

	var handler slog.Handler
	if cfg.Format == "json" {
		handler = slog.NewJSONHandler(writer, opts)
	} else {
		handler = slog.NewTextHandler(writer, opts)
	}

	logger := slog.New(handler)
	slog.SetDefault(logger)
	return logger, nil
}

func parseLevel(s string) slog.Level {
	switch strings.ToLower(s) {
	case "error":
		return slog.LevelError
	case "warn", "warning":
		return slog.LevelWarn
	case "debug":
		return slog.LevelDebug
	default:
		return slog.LevelInfo
	}
}

// redactAttr replaces sensitive attribute values in log output.
// Aligned with OWASP Logging Cheat Sheet and NIST AU-3.
func redactAttr(groups []string, a slog.Attr) slog.Attr {
	key := strings.ToLower(a.Key)

	// Critical: never log these
	if strings.Contains(key, "private_key") || strings.Contains(key, "passphrase") ||
		strings.Contains(key, "password") || strings.Contains(key, "secret") ||
		strings.Contains(key, "seed") || strings.Contains(key, "seal_key") {
		return slog.String(a.Key, "[REDACTED-CRITICAL]")
	}

	// Sensitive: redact but show fingerprint
	if strings.Contains(key, "hash") || strings.Contains(key, "signature") {
		val := a.Value.String()
		if len(val) > 8 {
			return slog.String(a.Key, val[:4]+".."+val[len(val)-4:])
		}
	}

	// Sensitive: public keys show fingerprint only
	if strings.Contains(key, "public_key") || strings.Contains(key, "holder_key") {
		val := a.Value.String()
		if len(val) > 8 {
			return slog.String(a.Key, "holder:"+val[:4]+"...")
		}
	}

	return a
}
