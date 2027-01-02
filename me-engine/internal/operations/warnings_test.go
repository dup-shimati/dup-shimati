package operations

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
)

func TestResponsesCarryBrokenRules(t *testing.T) {
	reg := me.NewRegistry()
	if err := physics.RegisterAll(reg); err != nil {
		t.Fatal(err)
	}
	cfg := me.NewConfiguration("t")
	if _, err := me.Evaluate(reg, cfg); err != nil {
		t.Fatal(err)
	}
	d := NewDispatcher(reg, cfg)
	six := me.IntVal(6)

	// Comparing reports on the alternate, and the current one stays clean.
	r := d.Execute(Request{Op: OpEnbilulu, Values: map[string]me.Value{"compact_dimensions": six}})
	if len(r.Warnings) != 1 || r.Warnings[0].Name != "m_theory_topology" {
		t.Errorf("compare warnings = %v", r.Warnings)
	}
	if r := d.Execute(Request{Op: OpZahrim}); len(r.Warnings) != 0 {
		t.Errorf("standard warnings = %v", r.Warnings)
	}

	// A set that breaks a rule succeeds and says so.
	r = d.Execute(Request{Op: OpAsaru, MeID: "compact_dimensions", Value: &six})
	if !r.OK || len(r.Warnings) != 1 {
		t.Errorf("set ok = %v, warnings = %v", r.OK, r.Warnings)
	}
	if r := d.Execute(Request{Op: OpZahrim}); len(r.Warnings) != 1 {
		t.Errorf("destiny warnings = %v", r.Warnings)
	}
}
