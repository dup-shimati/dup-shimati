package operations

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
)

// A comparison with a value that set would refuse has no meaningful delta.
func TestCompareRefusesWhatSetRefuses(t *testing.T) {
	reg := me.NewRegistry()
	if err := physics.RegisterAll(reg); err != nil {
		t.Fatal(err)
	}
	d := NewDispatcher(reg, me.NewConfiguration("t"))
	for id, v := range map[string]me.Value{
		"nope":               me.IntVal(1),
		"spatial_dimensions": me.IntVal(99),
		"total_dimensions":   me.IntVal(5),
	} {
		if r := d.Execute(Request{Op: OpEnbilulu, Values: map[string]me.Value{id: v}}); r.OK {
			t.Errorf("compare accepted %s=%v", id, v.Int)
		}
	}
	if r := d.Execute(Request{Op: OpEnbilulu, Values: map[string]me.Value{"spatial_dimensions": me.IntVal(4)}}); !r.OK {
		t.Errorf("valid comparison failed: %s", r.Error)
	}
}
