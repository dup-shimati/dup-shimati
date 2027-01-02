//go:build cgo

package server

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// These pin what docs/error-recovery.md says about copying a tablet.

func copyTablet(t *testing.T, from, to string) {
	t.Helper()
	if err := os.CopyFS(to, os.DirFS(from)); err != nil {
		t.Fatal(err)
	}
}

func openAt(dir, pass string) (*TabletServer, error) {
	return NewPersistentTabletServer(makeTestReg(), filepath.Join(dir, "wal"), filepath.Join(dir, "holder.key"), []byte(pass))
}

func set(t *testing.T, dir string, dims int64) {
	t.Helper()
	s, err := openAt(dir, "pass")
	if err != nil {
		t.Fatal(err)
	}
	defer s.Close()
	if err := s.SetMe("spatial_dimensions", me.IntVal(dims)); err != nil {
		t.Fatal(err)
	}
}

func state(t *testing.T, dir string) (int64, uint64) {
	t.Helper()
	s, err := openAt(dir, "pass")
	if err != nil {
		t.Fatalf("open %s: %v", dir, err)
	}
	defer s.Close()
	return s.GetConfig().Values["spatial_dimensions"].Int, s.HealthCheck().DecreeCount
}

func TestCopiedTabletRestores(t *testing.T) {
	live := t.TempDir()
	set(t, live, 4)
	backup := filepath.Join(t.TempDir(), "backup")
	copyTablet(t, live, backup)
	set(t, live, 5)

	restored := filepath.Join(t.TempDir(), "restored")
	copyTablet(t, backup, restored)
	if dims, n := state(t, restored); dims != 4 || n != 1 {
		t.Errorf("restored: %d dimensions, %d decrees, want 4 and 1", dims, n)
	}
	// A restored tablet keeps working, and the backup stays as it was.
	set(t, restored, 6)
	if dims, n := state(t, restored); dims != 6 || n != 2 {
		t.Errorf("after a write: %d dimensions, %d decrees, want 6 and 2", dims, n)
	}
	if dims, n := state(t, backup); dims != 4 || n != 1 {
		t.Errorf("backup changed: %d dimensions, %d decrees", dims, n)
	}
}

func TestPartialOrMixedBackupsAreRefused(t *testing.T) {
	live, other := t.TempDir(), t.TempDir()
	set(t, live, 4)
	set(t, other, 5)

	noKey := t.TempDir()
	copyTablet(t, filepath.Join(live, "wal"), filepath.Join(noKey, "wal"))
	if s, err := openAt(noKey, "pass"); err == nil {
		s.Close()
		t.Error("a log opened without its key")
	}
	if _, err := os.Stat(filepath.Join(noKey, "holder.key")); !os.IsNotExist(err) {
		t.Errorf("a new key appeared beside the old log: %v", err)
	}

	// The same passphrase does not make another tablet's key fit.
	mixed := t.TempDir()
	copyTablet(t, filepath.Join(live, "wal"), filepath.Join(mixed, "wal"))
	key, err := os.ReadFile(filepath.Join(other, "holder.key"))
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(mixed, "holder.key"), key, 0o600); err != nil {
		t.Fatal(err)
	}
	if s, err := openAt(mixed, "pass"); err == nil {
		s.Close()
		t.Error("a log opened with another tablet's key")
	}
}
