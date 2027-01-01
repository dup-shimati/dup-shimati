//go:build cgo

package main

import (
	"path/filepath"
	"strings"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/config"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
)

func TestKeyCommands(t *testing.T) {
	dir := t.TempDir()
	cfg := config.Default()
	cfg.Holder.KeyFile = filepath.Join(dir, "holder.key")
	cfg.Storage.WALDir = filepath.Join(dir, "wal")
	run := func(cmd, pass string) (string, error) {
		reg := me.NewRegistry()
		if err := physics.RegisterAll(reg); err != nil {
			t.Fatal(err)
		}
		var out strings.Builder
		err := keyCommand(&out, cmd, cfg, reg, []byte(pass))
		return out.String(), err
	}

	if _, err := run("key-show", ""); err == nil || !strings.Contains(err.Error(), "key-gen") {
		t.Errorf("key-show without a key: %v", err)
	}
	if _, err := run("key-gen", ""); err == nil || !strings.Contains(err.Error(), "TABLET_PASSPHRASE") {
		t.Errorf("key-gen without a passphrase: %v", err)
	}
	made, err := run("key-gen", "pass")
	if err != nil || !strings.Contains(made, "holder:") {
		t.Fatalf("key-gen: %q, %v", made, err)
	}
	shown, err := run("key-show", "")
	if err != nil || shown != made {
		t.Errorf("key-show = %q, %v; key-gen printed %q", shown, err, made)
	}
	if _, err := run("key-gen", "pass"); err == nil || !strings.Contains(err.Error(), "already exists") {
		t.Errorf("second key-gen: %v", err)
	}
}
