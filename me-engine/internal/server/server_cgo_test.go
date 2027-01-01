//go:build cgo

package server

import (
	"math"
	"os"
	"path/filepath"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

func TestCGoPersistentServer(t *testing.T) {
	dir := t.TempDir()
	walPath := filepath.Join(dir, "test.wal")

	s, err := openTest(walPath, "test-passphrase")
	if err != nil {
		t.Fatalf("NewPersistentTabletServer: %v", err)
	}
	defer s.Close()

	if !s.IsPersisted() {
		t.Error("should be persisted")
	}
	if s.Sequence() != 0 {
		t.Errorf("expected initial seq 0, got %d", s.Sequence())
	}
}

func TestCGoDeathState(t *testing.T) {
	dir := t.TempDir()
	walPath := filepath.Join(dir, "death.wal")

	s, err := openTest(walPath, "test-passphrase")
	if err != nil {
		t.Fatalf("NewPersistentTabletServer: %v", err)
	}
	defer s.Close()

	h := s.HealthCheck()
	if h.IsDead {
		t.Error("fresh server should not be dead")
	}
	if !h.Persisted {
		t.Error("should show as persisted")
	}
}

func TestCGoHealthCheckPersisted(t *testing.T) {
	dir := t.TempDir()
	walPath := filepath.Join(dir, "health.wal")

	s, err := openTest(walPath, "test-passphrase")
	if err != nil {
		t.Fatalf("NewPersistentTabletServer: %v", err)
	}
	defer s.Close()

	h := s.HealthCheck()
	if h.MeLam < 0 || h.MeLam > 1 {
		t.Errorf("me-lam out of range: %f", h.MeLam)
	}
	if h.MeLamStatus == "" {
		t.Error("missing status")
	}
	if !h.Persisted {
		t.Error("should be persisted")
	}
	// Gate position is 0-indexed (AnKi = 0 in the Seven Gates protocol).
	if h.GatePosition > 7 {
		t.Errorf("gate position out of range: %d", h.GatePosition)
	}
}

func TestCGoReadStatePersisted(t *testing.T) {
	dir := t.TempDir()
	walPath := filepath.Join(dir, "read.wal")

	s, err := openTest(walPath, "test-passphrase")
	if err != nil {
		t.Fatalf("NewPersistentTabletServer: %v", err)
	}
	defer s.Close()

	view := s.ReadState()
	if len(view.ME) == 0 {
		t.Error("expected non-empty ME in gate view")
	}
}

func TestCGoTraverseGatePersisted(t *testing.T) {
	dir := t.TempDir()
	walPath := filepath.Join(dir, "gate.wal")

	s, err := openTest(walPath, "test-passphrase")
	if err != nil {
		t.Fatalf("NewPersistentTabletServer: %v", err)
	}
	defer s.Close()

	if _, err := s.TraverseGate("descend", 0); err != nil {
		t.Fatalf("descend: %v", err)
	}
	if _, err := s.TraverseGate("ascend", 0); err != nil {
		t.Fatalf("ascend: %v", err)
	}
}

func TestCGoCloseAndReopenIdempotent(t *testing.T) {
	dir := t.TempDir()
	walPath := filepath.Join(dir, "reopen.wal")

	s1, err := openTest(walPath, "test-passphrase")
	if err != nil {
		t.Fatalf("open 1: %v", err)
	}
	s1.Close()

	s2, err := openTest(walPath, "test-passphrase")
	if err != nil {
		t.Fatalf("open 2: %v", err)
	}
	s2.Close()

	s3, err := openTest(walPath, "test-passphrase")
	if err != nil {
		t.Fatalf("open 3: %v", err)
	}
	defer s3.Close()

	if !s3.IsPersisted() {
		t.Error("should be persisted after reopening")
	}
}

func openTest(dir, pass string) (*TabletServer, error) {
	return NewPersistentTabletServer(makeTestReg(), dir, dir+".key", []byte(pass))
}

func dims(s *TabletServer) int64 { return s.GetConfig().Values["spatial_dimensions"].Int }

func TestCGoSetSurvivesRestart(t *testing.T) {
	dir := filepath.Join(t.TempDir(), "wal")
	s, err := openTest(dir, "right")
	if err != nil {
		t.Fatal(err)
	}
	for _, v := range []int64{5, 7} {
		if err := s.SetMe("spatial_dimensions", me.IntVal(v)); err != nil {
			t.Fatalf("SetMe(%d): %v", v, err)
		}
	}
	s.Close()

	if _, err := openTest(dir, "wrong"); err == nil {
		t.Fatal("wrong passphrase opened the WAL")
	}

	s, err = openTest(dir, "right")
	if err != nil {
		t.Fatal(err)
	}
	defer s.Close()
	if got := dims(s); got != 7 {
		t.Errorf("restored %d, want 7", got)
	}
	if s.Sequence() != 2 {
		t.Errorf("sequence %d, want 2", s.Sequence())
	}
}

func TestCGoFailedWriteRestoresValue(t *testing.T) {
	s, err := openTest(filepath.Join(t.TempDir(), "wal"), "right")
	if err != nil {
		t.Fatal(err)
	}
	s.abzu.Close() // every later write fails
	if err := s.SetMe("spatial_dimensions", me.IntVal(9)); err == nil {
		t.Fatal("expected a write error")
	}
	if got := dims(s); got != 3 {
		t.Errorf("value %d, want the old value 3", got)
	}
	if err := s.SetMe("spatial_dimensions", me.IntVal(4)); err == nil {
		t.Error("server should be read-only")
	}
}

func TestCGoSecondOpenIsRefused(t *testing.T) {
	dir := filepath.Join(t.TempDir(), "wal")
	s, err := openTest(dir, "right")
	if err != nil {
		t.Fatal(err)
	}
	defer s.Close()
	if s2, err := openTest(dir, "right"); err == nil {
		s2.Close()
		t.Fatal("two writers on one WAL")
	}
}

func TestCGoNaNRejectedAndStaysWritable(t *testing.T) {
	reg := makeTestReg()
	_ = reg.Register(&me.Definition{ID: "f", Domain: me.DomainFloat, Min: 0, Max: 1, Default: me.FloatVal(0.5)})
	dir := filepath.Join(t.TempDir(), "wal")
	s, err := NewPersistentTabletServer(reg, dir, dir+".key", []byte("right"))
	if err != nil {
		t.Fatal(err)
	}
	defer s.Close()
	if err := s.SetMe("f", me.FloatVal(math.NaN())); err == nil {
		t.Fatal("NaN accepted")
	}
	if err := s.SetMe("f", me.FloatVal(0.25)); err != nil {
		t.Fatalf("server stopped accepting writes: %v", err)
	}
}

func TestCGoMissingKeyFailsClosed(t *testing.T) {
	dir := filepath.Join(t.TempDir(), "wal")
	s, err := openTest(dir, "right")
	if err != nil {
		t.Fatal(err)
	}
	if err := s.SetMe("spatial_dimensions", me.IntVal(5)); err != nil {
		t.Fatal(err)
	}
	s.Close()
	if err := os.Remove(dir + ".key"); err != nil {
		t.Fatal(err)
	}
	if _, err := openTest(dir, "right"); err == nil {
		t.Fatal("opened a WAL without its key")
	}
}

func TestCGoSetAfterCloseFails(t *testing.T) {
	s, err := openTest(filepath.Join(t.TempDir(), "wal"), "right")
	if err != nil {
		t.Fatal(err)
	}
	s.Close()
	if err := s.SetMe("spatial_dimensions", me.IntVal(5)); err == nil {
		t.Fatal("SetMe reported success for a change that was never saved")
	}
}
