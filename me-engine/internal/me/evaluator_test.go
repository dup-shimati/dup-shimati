package me_test

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
)

func TestRegistryRegistration(t *testing.T) {
	reg := me.NewRegistry()
	err := physics.RegisterAll(reg)
	if err != nil {
		t.Fatalf("RegisterAll failed: %v", err)
	}
	if reg.Count() < 15 {
		t.Errorf("expected at least 15 ME, got %d", reg.Count())
	}
}

func TestRegistryDuplicateRejected(t *testing.T) {
	reg := me.NewRegistry()
	def := &me.Definition{ID: "test_me", Domain: me.DomainInteger}
	if err := reg.Register(def); err != nil {
		t.Fatalf("first registration failed: %v", err)
	}
	if err := reg.Register(def); err == nil {
		t.Error("expected error on duplicate registration")
	}
}

func TestEvalOrderNoCycle(t *testing.T) {
	reg := me.NewRegistry()
	_ = physics.RegisterAll(reg)
	order, err := reg.EvalOrder()
	if err != nil {
		t.Fatalf("EvalOrder failed: %v", err)
	}
	if len(order) != reg.Count() {
		t.Errorf("eval order has %d entries, registry has %d", len(order), reg.Count())
	}
}

func TestEvalOrderDetectsCycle(t *testing.T) {
	reg := me.NewRegistry()
	_ = reg.Register(&me.Definition{
		ID: "a", Domain: me.DomainInteger, Computed: true, DependsOn: []string{"b"},
		Effect: func(deps map[string]me.Value) (me.Value, me.Fidelity, error) {
			return me.IntVal(0), me.FidelityExact, nil
		},
	})
	_ = reg.Register(&me.Definition{
		ID: "b", Domain: me.DomainInteger, Computed: true, DependsOn: []string{"a"},
		Effect: func(deps map[string]me.Value) (me.Value, me.Fidelity, error) {
			return me.IntVal(0), me.FidelityExact, nil
		},
	})
	_, err := reg.EvalOrder()
	if err == nil {
		t.Error("expected cycle detection error")
	}
}

func TestEvaluateComputedWithoutEffect(t *testing.T) {
	// A computed ME with no effect function must return an error, not hang.
	// (The previous channel-based evaluator could deadlock on this path.)
	reg := me.NewRegistry()
	_ = reg.Register(&me.Definition{
		ID: "base", Domain: me.DomainInteger, Default: me.IntVal(1),
	})
	_ = reg.Register(&me.Definition{
		ID: "derived", Domain: me.DomainInteger, Computed: true,
		DependsOn: []string{"base"},
		Effect:    nil,
	})

	cfg := me.NewConfiguration("missing-effect")
	if _, err := me.Evaluate(reg, cfg); err == nil {
		t.Error("expected error for computed ME with no effect function")
	}
}

func TestEvaluateBaseline3D(t *testing.T) {
	reg := me.NewRegistry()
	_ = physics.RegisterAll(reg)

	cfg := me.NewConfiguration("test-3d")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(7))
	cfg.Set("compact_radius_meters", me.FloatVal(1.616e-35))
	cfg.Set("compact_topology", me.EnumVal("g2_holonomy"))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))
	cfg.Set("strong_coupling", me.FloatVal(0.118))
	cfg.Set("weak_coupling", me.FloatVal(1.166e-5))

	n, err := me.Evaluate(reg, cfg)
	if err != nil {
		t.Fatalf("evaluation failed: %v", err)
	}
	if n == 0 {
		t.Error("expected some computed ME to be evaluated")
	}
	if !cfg.Resolved {
		t.Error("config should be marked resolved after evaluation")
	}

	// Check known exact results for 3 spatial dimensions.
	assertBool(t, cfg, "orbital_stability", true)
	assertBool(t, cfg, "atomic_binding", true)
	assertBool(t, cfg, "stellar_formation", true)
	assertBool(t, cfg, "molecular_chemistry", true)

	// Force law exponent should be d-1 = 2.
	assertFloat(t, cfg, "force_law_exponent", 2.0)

	// Thermodynamic cost: (3+7)/10 = 1.0
	assertFloat(t, cfg, "thermodynamic_cost", 1.0)

	// Biological viability should be positive.
	v, ok := cfg.Get("biological_viability")
	if !ok {
		t.Error("biological_viability not found")
	} else if v.Float <= 0 {
		t.Errorf("expected positive biological_viability, got %f", v.Float)
	}
}

func TestEvaluate11D(t *testing.T) {
	reg := me.NewRegistry()
	_ = physics.RegisterAll(reg)

	cfg := me.NewConfiguration("test-11d")
	cfg.Set("spatial_dimensions", me.IntVal(11))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(0))
	cfg.Set("compact_radius_meters", me.FloatVal(1.616e-35))
	cfg.Set("compact_topology", me.EnumVal("toroidal"))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))
	cfg.Set("strong_coupling", me.FloatVal(0.118))
	cfg.Set("weak_coupling", me.FloatVal(1.166e-5))

	_, err := me.Evaluate(reg, cfg)
	if err != nil {
		t.Fatalf("evaluation failed: %v", err)
	}

	// In 11 spatial dimensions: no stable orbits, no atomic binding.
	assertBool(t, cfg, "orbital_stability", false)
	assertBool(t, cfg, "atomic_binding", false)
	assertBool(t, cfg, "stellar_formation", false)

	// Force law exponent = 10 (d-1).
	assertFloat(t, cfg, "force_law_exponent", 10.0)

	// No molecular chemistry -> no biological viability.
	assertBool(t, cfg, "molecular_chemistry", false)
	assertFloat(t, cfg, "biological_viability", 0.0)
	assertFloat(t, cfg, "lifespan_scaling", 0.0)
}

func TestValidation(t *testing.T) {
	reg := me.NewRegistry()
	_ = physics.RegisterAll(reg)

	cfg := me.NewConfiguration("test-invalid")
	cfg.Set("spatial_dimensions", me.IntVal(100)) // Out of range [1,26].

	errs := me.ValidateConfiguration(reg, cfg)
	if len(errs) == 0 {
		t.Error("expected validation error for spatial_dimensions=100")
	}
}

func TestValueTypes(t *testing.T) {
	// Integer.
	v := me.IntVal(42)
	if v.AsFloat64() != 42.0 {
		t.Errorf("IntVal.AsFloat64() = %f, want 42.0", v.AsFloat64())
	}
	if v.String() != "42" {
		t.Errorf("IntVal.String() = %q, want \"42\"", v.String())
	}

	// Float.
	v = me.FloatVal(3.14)
	if v.String() != "3.14" {
		t.Errorf("FloatVal.String() = %q, want \"3.14\"", v.String())
	}

	// Bool.
	v = me.BoolVal(true)
	if v.AsFloat64() != 1.0 {
		t.Errorf("BoolVal(true).AsFloat64() = %f, want 1.0", v.AsFloat64())
	}

	// Enum.
	v = me.EnumVal("g2_holonomy")
	if v.String() != "g2_holonomy" {
		t.Errorf("EnumVal.String() = %q", v.String())
	}
}

// --- Helpers ---

func assertBool(t *testing.T, cfg *me.Configuration, meID string, expected bool) {
	t.Helper()
	v, ok := cfg.Get(meID)
	if !ok {
		t.Errorf("%s not found in config", meID)
		return
	}
	if v.Bool != expected {
		t.Errorf("%s = %t, expected %t", meID, v.Bool, expected)
	}
}

func assertFloat(t *testing.T, cfg *me.Configuration, meID string, expected float64) {
	t.Helper()
	v, ok := cfg.Get(meID)
	if !ok {
		t.Errorf("%s not found in config", meID)
		return
	}
	actual := v.AsFloat64()
	diff := actual - expected
	if diff < 0 {
		diff = -diff
	}
	if diff > 0.001 {
		t.Errorf("%s = %f, expected %f", meID, actual, expected)
	}
}
