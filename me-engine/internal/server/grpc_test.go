package server

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/stability"
)

func makeTestReg() *me.Registry {
	reg := me.NewRegistry()
	_ = reg.Register(&me.Definition{
		ID: "spatial_dimensions", Domain: me.DomainInteger,
		Min: 1, Max: 26, Default: me.IntVal(3),
	})
	_ = reg.Register(&me.Definition{
		ID: "temporal_dimensions", Domain: me.DomainInteger,
		Min: 0, Max: 3, Default: me.IntVal(1),
	})
	return reg
}

func TestNewTabletServer(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()
	if s.Sequence() != 0 {
		t.Errorf("expected 0, got %d", s.Sequence())
	}
	if s.IsPersisted() {
		t.Error("in-memory server should not be persisted")
	}
}

func TestSetMe(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()
	if err := s.SetMe("spatial_dimensions", me.IntVal(5)); err != nil {
		t.Fatalf("SetMe: %v", err)
	}
	if s.Sequence() != 1 {
		t.Errorf("expected 1, got %d", s.Sequence())
	}
	cfg := s.GetConfig()
	v, ok := cfg.Get("spatial_dimensions")
	if !ok || v.Int != 5 {
		t.Errorf("expected 5, got %v", v)
	}
}

func TestSetMeRejectsUnknown(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()
	if err := s.SetMe("nonexistent", me.IntVal(1)); err == nil {
		t.Error("should reject unknown ME")
	}
}

func TestSetMeRejectsOutOfRange(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()
	if err := s.SetMe("spatial_dimensions", me.IntVal(100)); err == nil {
		t.Error("should reject out of range")
	}
}

func TestHealthCheck(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()
	h := s.HealthCheck()
	if h.MeLam < 0 || h.MeLam > 1 {
		t.Errorf("me-lam out of range: %f", h.MeLam)
	}
	if h.MeLamStatus == "" {
		t.Error("missing status")
	}
	if h.Persisted {
		t.Error("in-memory should not be persisted")
	}
	if h.IsDead {
		t.Error("should not be dead")
	}
}

func TestUpdateMeLam(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()
	s.UpdateMeLamComponents(stability.Components{E: 0.8, D: 0.7, N: 0.6, C: 0.5, I: 0.9})
	h := s.HealthCheck()
	if h.Components.E != 0.8 {
		t.Errorf("expected E=0.8, got %f", h.Components.E)
	}
}

func TestGetConfigIsCopy(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()
	c1 := s.GetConfig()
	c2 := s.GetConfig()
	c1.Set("spatial_dimensions", me.IntVal(99))
	v, _ := c2.Get("spatial_dimensions")
	if v.Int == 99 {
		t.Error("should be a copy")
	}
}

func TestSequenceIncrements(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()
	_ = s.SetMe("spatial_dimensions", me.IntVal(4))
	_ = s.SetMe("spatial_dimensions", me.IntVal(5))
	if s.Sequence() != 2 {
		t.Errorf("expected 2, got %d", s.Sequence())
	}
}

func TestTraverseGate(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()
	if _, err := s.TraverseGate("descend", 0); err != nil {
		t.Fatalf("descend: %v", err)
	}
	if _, err := s.TraverseGate("ascend", 0); err != nil {
		t.Fatalf("ascend: %v", err)
	}
	if _, err := s.TraverseGate("jump", 5); err != nil {
		t.Fatalf("jump: %v", err)
	}
}

func TestTraverseGateInvalid(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()
	if _, err := s.TraverseGate("teleport", 0); err == nil {
		t.Error("should reject unknown direction")
	}
}

func TestRunAnnuna(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()
	verdicts, _ := s.RunAnnuna()
	if len(verdicts) != 7 {
		t.Errorf("expected 7, got %d", len(verdicts))
	}
}

func TestCloseIsIdempotent(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	s.Close()
	s.Close() // Should not panic
}
