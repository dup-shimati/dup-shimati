package physics

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/loader"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// Evaluation runs the rule of computed ME only. A rule on any other ME never
// runs and leaves its value at zero.
func TestEveryRuleRuns(t *testing.T) {
	defs, err := loader.Definitions(compiled)
	if err != nil {
		t.Fatal(err)
	}
	for _, def := range defs {
		if def.Effect != nil && !def.Computed {
			t.Errorf("%s has a rule but is not computed", def.ID)
		}
	}
	if got := evaluate(t, 3, 7); got == nil {
		t.Fatal("no configuration")
	} else if v, ok := got.Get("total_dimensions"); !ok || v.Int != 11 {
		t.Errorf("total_dimensions = %v, want %v", v, me.IntVal(11))
	}
}
