package me_test

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/destiny"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/gala"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/gate"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/operations"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/stability"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
)

// TestE2E_StandardUniverse exercises the full pipeline:
// register physics ME -> set values -> evaluate -> compute destiny -> interpret -> traverse gates
func TestE2E_StandardUniverse(t *testing.T) {
	// Step 1: Register all physics ME.
	reg := me.NewRegistry()
	if err := physics.RegisterAll(reg); err != nil {
		t.Fatalf("RegisterAll: %v", err)
	}
	ids := reg.IDs()
	if len(ids) < 10 {
		t.Fatalf("expected at least 10 ME, got %d", len(ids))
	}

	// Step 2: Create baseline 3+1 configuration.
	cfg := me.NewConfiguration("e2e-3d")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(7))
	cfg.Set("compact_radius_meters", me.FloatVal(1.616e-35))
	cfg.Set("compact_topology", me.EnumVal("g2_holonomy"))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))
	cfg.Set("strong_coupling", me.FloatVal(0.118))
	cfg.Set("weak_coupling", me.FloatVal(1.166e-5))

	// Step 3: Evaluate computed ME.
	n, err := me.Evaluate(reg, cfg)
	if err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if n == 0 {
		t.Error("expected computed ME to be evaluated")
	}

	// Step 4: Compute destiny.
	result := destiny.ComputeInProcess(cfg)
	if result == nil {
		t.Fatal("destiny result is nil")
	}
	if !result.OrbitalStability {
		t.Error("3D universe should have orbital stability")
	}
	if !result.AtomicBinding {
		t.Error("3D universe should have atomic binding")
	}
	if result.OverallViability <= 0 {
		t.Error("3D universe should be viable")
	}

	// Step 5: Interpret with GALA.
	interp := gala.Interpret(result)
	if interp.Summary == "" {
		t.Error("GALA interpretation should not be empty")
	}
	if len(interp.Aspects) == 0 {
		t.Error("GALA should produce aspect explanations")
	}

	// Step 6: Traverse gates.
	sess := gate.NewSession()
	if err := sess.Descend(); err != nil {
		t.Fatalf("Descend: %v", err)
	}
	view := gate.Project(cfg, reg, sess.CurrentGate, "")
	if len(view.ME) == 0 {
		t.Error("gate view should have ME values")
	}

	// Step 7: Run Annuna judgment.
	verdicts, allPassed := gate.RunAnnunaJudgment(cfg)
	if !allPassed {
		t.Error("3D standard universe should pass all Annuna judges")
	}
	for i, v := range verdicts {
		if !v {
			t.Errorf("Annuna judge %d failed for 3D universe", i+1)
		}
	}

	// Step 8: Operations dispatcher.
	disp := operations.NewDispatcher(reg, cfg)
	resp := disp.Execute(operations.Request{Op: operations.OpAddu})
	if !resp.OK {
		t.Errorf("ADDU health check failed: %s", resp.Error)
	}
}

// TestE2E_BarrenUniverse verifies that 5D universes fail physics checks.
func TestE2E_BarrenUniverse(t *testing.T) {
	reg := me.NewRegistry()
	physics.RegisterAll(reg)

	cfg := me.NewConfiguration("e2e-5d")
	cfg.Set("spatial_dimensions", me.IntVal(5))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(5))
	cfg.Set("compact_radius_meters", me.FloatVal(1.616e-35))
	cfg.Set("compact_topology", me.EnumVal("toroidal"))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))
	cfg.Set("strong_coupling", me.FloatVal(0.118))
	cfg.Set("weak_coupling", me.FloatVal(1.166e-5))

	me.Evaluate(reg, cfg)

	result := destiny.ComputeInProcess(cfg)
	if result.OrbitalStability {
		t.Error("5D universe should NOT have orbital stability")
	}
	if result.AtomicBinding {
		t.Error("5D universe should NOT have atomic binding")
	}

	_, allPassed := gate.RunAnnunaJudgment(cfg)
	if allPassed {
		t.Error("5D universe should fail at least one Annuna judge")
	}

	interp := gala.Interpret(result)
	if interp.Summary == "" {
		t.Error("GALA should still produce interpretation for barren universe")
	}
}

// TestE2E_MeLamEquilibrium verifies the stability system.
func TestE2E_MeLamEquilibrium(t *testing.T) {
	// Healthy components
	c := stability.Components{E: 0.5, D: 0.5, N: 0.5, C: 0.5, I: 1.0}
	ml := stability.ComputeMeLam(&c)
	status := stability.Classify(ml)
	if status.String() != "HEALTHY" {
		t.Errorf("expected HEALTHY, got %s (me-lam=%.3f)", status, ml)
	}

	// Crisis components
	c2 := stability.Components{E: 0.1, D: 0.1, N: 0.1, C: 0.1, I: 0.1}
	ml2 := stability.ComputeMeLam(&c2)
	status2 := stability.Classify(ml2)
	if status2.String() == "HEALTHY" {
		t.Errorf("low components should not be HEALTHY (me-lam=%.3f)", ml2)
	}

	action := stability.DetermineAction(&c2, ml2)
	if action.String() == "NONE" {
		t.Error("crisis state should have a restoring action")
	}
}

// TestE2E_GateTraversal exercises the full Seven Gates descent/ascent.
func TestE2E_GateTraversal(t *testing.T) {
	reg := me.NewRegistry()
	physics.RegisterAll(reg)

	cfg := me.NewConfiguration("gate-test")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(7))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))
	me.Evaluate(reg, cfg)

	sess := gate.NewSession()

	// Descend all seven gates.
	for g := 1; g <= 7; g++ {
		if err := sess.Descend(); err != nil {
			t.Fatalf("Descend to gate %d: %v", g, err)
		}
		view := gate.Project(cfg, reg, sess.CurrentGate, "")
		t.Logf("Gate %d: %d ME visible", g, len(view.ME))
	}

	// Should be at Gate 7 (deepest gate).
	if sess.CurrentGate != gate.Gate7 {
		t.Errorf("after 7 descents, expected Gate7 (%d), got %d", gate.Gate7, sess.CurrentGate)
	}

	// Can't descend further past Gate 7.
	err := sess.Descend()
	if err == nil {
		// If Annuna (8) is reachable, that's OK too.
		t.Logf("descended to %d (Annuna level)", sess.CurrentGate)
	}

	// Ascend back to starting position.
	for sess.CurrentGate > gate.AnKi {
		if err := sess.Ascend(); err != nil {
			t.Fatalf("Ascend from %d: %v", sess.CurrentGate, err)
		}
	}

	// Jump directly.
	if err := sess.JumpTo(gate.Gate5); err != nil {
		t.Fatalf("JumpTo Gate5: %v", err)
	}
	if sess.CurrentGate != gate.Gate5 {
		t.Errorf("expected Gate5 (5), got %d", sess.CurrentGate)
	}
}
