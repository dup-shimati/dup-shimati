package physics

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// physics.me declares these as (0.0, x], so zero is outside them.
func TestExclusiveLowerBoundRefusesTheBound(t *testing.T) {
	reg := me.NewRegistry()
	if err := RegisterAll(reg); err != nil {
		t.Fatal(err)
	}
	for _, id := range []string{"gravity_coupling", "compact_radius_meters"} {
		def, _ := reg.Get(id)
		if err := def.Validate(me.FloatVal(0)); err == nil {
			t.Errorf("%s accepted 0", id)
		}
		if err := def.Validate(def.Default); err != nil {
			t.Errorf("%s refused its default: %v", id, err)
		}
	}
}
