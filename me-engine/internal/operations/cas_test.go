package operations

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
)

func TestCompareAndSetValidates(t *testing.T) {
	reg := me.NewRegistry()
	if err := physics.RegisterAll(reg); err != nil {
		t.Fatal(err)
	}
	cfg := me.NewConfiguration("t")
	if _, err := me.Evaluate(reg, cfg); err != nil {
		t.Fatal(err)
	}
	d := NewDispatcher(reg, cfg)
	bad := me.EnumVal("x")
	resp := d.Execute(Request{Op: OpAsarualimnunna, MeID: "spatial_dimensions", Value: &bad})
	if resp.OK {
		t.Error("an enum was accepted for an integer ME")
	}
	if got := cfg.Values["spatial_dimensions"]; got != me.IntVal(3) {
		t.Errorf("value changed to %+v", got)
	}
}
