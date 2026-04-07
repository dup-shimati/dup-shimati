package gate

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

func TestGateNames(t *testing.T) {
	for g := AnKi; g <= Annuna; g++ {
		name := g.Name()
		if name == "" {
			t.Errorf("gate %d has empty name", g)
		}
	}
}

func TestSessionDescend(t *testing.T) {
	s := NewSession()
	if s.CurrentGate != AnKi {
		t.Fatalf("expected AnKi, got %d", s.CurrentGate)
	}
	for i := 0; i < 8; i++ {
		err := s.Descend()
		if err != nil {
			t.Fatalf("descend %d failed: %v", i+1, err)
		}
	}
	if s.CurrentGate != Annuna {
		t.Fatalf("expected Annuna (8), got %d", s.CurrentGate)
	}
	err := s.Descend()
	if err == nil {
		t.Fatal("expected error descending past Annuna")
	}
}

func TestSessionAscend(t *testing.T) {
	s := NewSession()
	s.CurrentGate = Annuna
	for i := 0; i < 8; i++ {
		err := s.Ascend()
		if err != nil {
			t.Fatalf("ascend %d failed: %v", i+1, err)
		}
	}
	if s.CurrentGate != AnKi {
		t.Fatalf("expected AnKi, got %d", s.CurrentGate)
	}
	err := s.Ascend()
	if err == nil {
		t.Fatal("expected error ascending past AnKi")
	}
}

func TestSessionLock(t *testing.T) {
	s := NewSession()
	s.Lock()
	err := s.Descend()
	if err == nil {
		t.Fatal("expected error on locked descent")
	}
	s.Unlock()
	err = s.Descend()
	if err != nil {
		t.Fatalf("unexpected error after unlock: %v", err)
	}
}

func TestSessionJumpTo(t *testing.T) {
	s := NewSession()
	err := s.JumpTo(Gate5)
	if err != nil {
		t.Fatalf("jump failed: %v", err)
	}
	if s.CurrentGate != Gate5 {
		t.Fatalf("expected Gate5, got %d", s.CurrentGate)
	}
}

func TestProjectStripsLayers(t *testing.T) {
	reg := me.NewRegistry()
	_ = reg.Register(&me.Definition{
		ID: "spatial_dimensions", Description: "Spatial dims",
		Domain: me.DomainInteger, Min: 1, Max: 26,
		Default: me.IntVal(3),
	})
	_ = reg.Register(&me.Definition{
		ID: "orbital_stability", Description: "Orbits stable",
		Domain: me.DomainBoolean,
		Default: me.BoolVal(true), Computed: true,
	})

	cfg := me.NewConfiguration("test")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("orbital_stability", me.BoolVal(true))
	cfg.Fidelities["orbital_stability"] = me.FidelityExact

	// Full view at An.ki.
	v0 := Project(cfg, reg, AnKi, "A viable universe")
	if v0.Narrative == "" {
		t.Error("narrative should be present at AnKi")
	}
	if v0.Labels == nil || len(v0.Labels) == 0 {
		t.Error("labels should be present at AnKi")
	}
	if v0.Computed == nil || len(v0.Computed) == 0 {
		t.Error("computed should be present at AnKi")
	}

	// Gate 1: narrative stripped.
	v1 := Project(cfg, reg, Gate1, "A viable universe")
	if v1.Narrative != "" {
		t.Error("narrative should be stripped at Gate 1")
	}

	// Gate 2: labels stripped.
	v2 := Project(cfg, reg, Gate2, "")
	if v2.Labels != nil {
		t.Error("labels should be stripped at Gate 2")
	}

	// Gate 6: computed + fidelity stripped.
	v6 := Project(cfg, reg, Gate6, "")
	if v6.Computed != nil {
		t.Error("computed should be stripped at Gate 6")
	}
	if v6.Fidelity != nil {
		t.Error("fidelity should be stripped at Gate 6")
	}

	// Raw ME should always be present.
	if len(v6.ME) == 0 {
		t.Error("raw ME should always be visible")
	}
}

func TestAnnunaJudgment(t *testing.T) {
	cfg := me.NewConfiguration("standard")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(7))
	cfg.Set("atomic_binding", me.BoolVal(true))
	cfg.Set("orbital_stability", me.BoolVal(true))
	cfg.Set("molecular_chemistry", me.BoolVal(true))
	cfg.Set("thermodynamic_cost", me.FloatVal(1.0))
	cfg.Set("biological_viability", me.FloatVal(0.73))

	verdicts, allPassed := RunAnnunaJudgment(cfg)
	if !allPassed {
		for i, v := range verdicts {
			if !v {
				t.Errorf("judge %d failed for standard config", i+1)
			}
		}
	}
}

func TestAnnunaRejectsUnstable(t *testing.T) {
	cfg := me.NewConfiguration("5d")
	cfg.Set("spatial_dimensions", me.IntVal(5))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(5))
	cfg.Set("atomic_binding", me.BoolVal(false))
	cfg.Set("orbital_stability", me.BoolVal(false))
	cfg.Set("molecular_chemistry", me.BoolVal(false))
	cfg.Set("thermodynamic_cost", me.FloatVal(1.5))
	cfg.Set("biological_viability", me.FloatVal(0.0))

	verdicts, allPassed := RunAnnunaJudgment(cfg)
	if allPassed {
		t.Fatal("5D config should NOT pass all Annuna judges")
	}
	if verdicts[1] {
		t.Error("judge 2 should fail (no atomic binding)")
	}
	if verdicts[2] {
		t.Error("judge 3 should fail (no orbital stability)")
	}
}

func TestProjectEmptyConfig(t *testing.T) {
	reg := me.NewRegistry()
	cfg := me.NewConfiguration("empty")
	v := Project(cfg, reg, AnKi, "empty universe")
	if len(v.ME) != 0 {
		t.Error("empty config should produce empty ME view")
	}
}

func TestAnnunaWithMissingME(t *testing.T) {
	// Partial config: some ME missing
	cfg := me.NewConfiguration("partial")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	// Missing temporal_dimensions, atomic_binding, etc.

	verdicts, allPassed := RunAnnunaJudgment(cfg)
	// Should handle gracefully (using GetInt/GetBool defaults)
	_ = verdicts
	_ = allPassed
	// Just verify no panic
}
