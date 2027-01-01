//go:build cgo

package server

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/bridge"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

func TestHolderKeyKeepsItsArgon2Settings(t *testing.T) {
	dir := t.TempDir()
	wal, key := filepath.Join(dir, "wal"), filepath.Join(dir, "key")
	light := bridge.KdfParams{MemoryKiB: 65536, Iterations: 3, Lanes: 1}

	s, err := NewPersistentTabletServer(makeTestReg(), wal, key, []byte("pass"), light)
	if err != nil {
		t.Fatal(err)
	}
	if err := s.SetMe("spatial_dimensions", me.IntVal(5)); err != nil {
		t.Fatal(err)
	}
	s.Close()

	// A later config change must not lock the holder out.
	other := bridge.KdfParams{MemoryKiB: 262144, Iterations: 4, Lanes: 2}
	s, err = NewPersistentTabletServer(makeTestReg(), wal, key, []byte("pass"), other)
	if err != nil {
		t.Fatalf("reopen with other settings: %v", err)
	}
	s.Close()
}

func TestWeakArgon2SettingsCreateNoKey(t *testing.T) {
	dir := t.TempDir()
	key := filepath.Join(dir, "key")
	weak := bridge.KdfParams{MemoryKiB: 1024, Iterations: 3, Lanes: 1}

	_, err := NewPersistentTabletServer(makeTestReg(), filepath.Join(dir, "wal"), key, []byte("pass"), weak)
	if err == nil || !strings.Contains(err.Error(), "argon2") {
		t.Fatalf("got %v, want an argon2 error", err)
	}
	if _, err := os.Stat(key); !os.IsNotExist(err) {
		t.Errorf("a key file appeared: %v", err)
	}
}
