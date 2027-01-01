package physics

import (
	"math"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

func evaluate(t *testing.T, spatial, compact int64) *me.Configuration {
	t.Helper()
	reg := me.NewRegistry()
	if err := RegisterAll(reg); err != nil {
		t.Fatal(err)
	}
	cfg := me.NewConfiguration("test")
	cfg.Set("spatial_dimensions", me.IntVal(spatial))
	cfg.Set("compact_dimensions", me.IntVal(compact))
	if _, err := me.Evaluate(reg, cfg); err != nil {
		t.Fatal(err)
	}
	return cfg
}

// The values follow emesh/stdlib/physics.me, worked out by hand.
func TestRules(t *testing.T) {
	cases := []struct {
		spatial, compact int64
		numbers          map[string]float64
		stable           bool
	}{
		{3, 7, map[string]float64{
			"force_law_exponent": 2, "thermodynamic_cost": 1,
			"degrees_of_freedom_per_particle": 6, "planck_length": 1.616e-35,
			"dna_stability": 0.95, "synaptic_efficiency": 0.85,
			"biological_viability": 0.8075, "lifespan_scaling": 0.8075,
		}, true},
		{4, 7, map[string]float64{
			"force_law_exponent": 3, "thermodynamic_cost": 1.1,
			"degrees_of_freedom_per_particle": 10, "dna_stability": 0,
			"biological_viability": 0, "lifespan_scaling": 0,
		}, false},
		// The formula gives 2.69 here. The declared range caps it at 1.
		{3, 0, map[string]float64{"thermodynamic_cost": 0.3, "biological_viability": 1, "lifespan_scaling": 1 / 0.3}, true},
	}
	for _, c := range cases {
		cfg := evaluate(t, c.spatial, c.compact)
		for id, want := range c.numbers {
			got := cfg.Values[id]
			if got.Kind != me.DomainFloat || math.Abs(got.Float-want) > math.Abs(want)*1e-9 {
				t.Errorf("%d+%d %s = %+v, want %g", c.spatial, c.compact, id, got, want)
			}
		}
		for _, id := range []string{"orbital_stability", "atomic_binding", "stellar_formation", "molecular_chemistry"} {
			if got := cfg.Values[id]; got.Kind != me.DomainBoolean || got.Bool != c.stable {
				t.Errorf("%d+%d %s = %+v, want %v", c.spatial, c.compact, id, got, c.stable)
			}
		}
	}
}

func TestEveryRuleHasAGroup(t *testing.T) {
	reg := me.NewRegistry()
	if err := RegisterAll(reg); err != nil {
		t.Fatal(err)
	}
	if reg.Count() != 24 {
		t.Errorf("registry has %d ME, physics.me defines 24", reg.Count())
	}
	for _, id := range reg.IDs() {
		if def, _ := reg.Get(id); def.Group < 1 || def.Group > 6 {
			t.Errorf("%s has group %d", id, def.Group)
		}
	}
}

func TestPlanckBridgeOrders(t *testing.T) {
	reg := me.NewRegistry()
	if err := RegisterAll(reg); err != nil {
		t.Fatal(err)
	}
	cfg := me.NewConfiguration("test")
	cfg.Set("compact_radius_meters", me.FloatVal(1e-3))
	if _, err := me.Evaluate(reg, cfg); err != nil {
		t.Fatal(err)
	}
	want := math.Log10(1e-3 / 1.616e-35)
	if got := cfg.Values["planck_bridge_orders"].Float; math.Abs(got-want) > 1e-9 {
		t.Errorf("planck_bridge_orders = %g, want %g", got, want)
	}
}
