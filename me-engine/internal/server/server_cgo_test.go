//go:build cgo

package server

import (
	"path/filepath"
	"testing"
)

func TestCGoPersistentServer(t *testing.T) {
	dir := t.TempDir()
	walPath := filepath.Join(dir, "test.wal")

	s, err := NewPersistentTabletServer(makeTestReg(), walPath, nil)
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

	s, err := NewPersistentTabletServer(makeTestReg(), walPath, nil)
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

	s, err := NewPersistentTabletServer(makeTestReg(), walPath, nil)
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

	s, err := NewPersistentTabletServer(makeTestReg(), walPath, nil)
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

	s, err := NewPersistentTabletServer(makeTestReg(), walPath, nil)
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

	s1, err := NewPersistentTabletServer(makeTestReg(), walPath, nil)
	if err != nil {
		t.Fatalf("open 1: %v", err)
	}
	s1.Close()

	s2, err := NewPersistentTabletServer(makeTestReg(), walPath, nil)
	if err != nil {
		t.Fatalf("open 2: %v", err)
	}
	s2.Close()

	s3, err := NewPersistentTabletServer(makeTestReg(), walPath, nil)
	if err != nil {
		t.Fatalf("open 3: %v", err)
	}
	defer s3.Close()

	if !s3.IsPersisted() {
		t.Error("should be persisted after reopening")
	}
}
