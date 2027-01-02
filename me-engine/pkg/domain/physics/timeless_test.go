package physics

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/destiny"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// The rule and the destiny calculation must agree that nothing lives without
// a time dimension.
func TestNoTimeMeansNoViability(t *testing.T) {
	reg := me.NewRegistry()
	if err := RegisterAll(reg); err != nil {
		t.Fatal(err)
	}
	cfg := me.NewConfiguration("test")
	cfg.Set("temporal_dimensions", me.IntVal(0))
	if _, err := me.Evaluate(reg, cfg); err != nil {
		t.Fatal(err)
	}
	rule, _ := cfg.Get("biological_viability")
	calc := destiny.ComputeInProcess(cfg).OverallViability
	if rule.Float != 0 || calc != 0 {
		t.Errorf("rule = %v, calculation = %v, want 0", rule.Float, calc)
	}
}
