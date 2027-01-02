package operations

import (
	"strings"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
)

// Ten percent of a small integer truncates to nothing or to a whole step.
func TestSensitivityStepsIntegersByOne(t *testing.T) {
	reg := me.NewRegistry()
	if err := physics.RegisterAll(reg); err != nil {
		t.Fatal(err)
	}
	cfg := me.NewConfiguration("t")
	if _, err := me.Evaluate(reg, cfg); err != nil {
		t.Fatal(err)
	}
	d := NewDispatcher(reg, cfg)
	r := d.Execute(Request{Op: OpEpadun, MeID: "spatial_dimensions"})
	if !strings.Contains(r.Error, "| -1=") || !strings.Contains(r.Error, "| +1=") || strings.Contains(r.Error, "%") {
		t.Errorf("report = %q", r.Error)
	}
}
