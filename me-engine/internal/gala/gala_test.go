package gala

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/destiny"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

func TestInterpretViableUniverse(t *testing.T) {
	cfg := me.NewConfiguration("standard")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(7))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))

	d := destiny.ComputeInProcess(cfg)
	interp := Interpret(d)

	if interp.Summary == "" {
		t.Error("summary should not be empty")
	}
	if len(interp.Aspects) == 0 {
		t.Error("should have aspects")
	}
	if len(interp.Judgments) != 7 {
		t.Errorf("expected 7 judgments, got %d", len(interp.Judgments))
	}
	if interp.Assessment == "" {
		t.Error("assessment should not be empty")
	}

	formatted := interp.Format()
	if len(formatted) < 100 {
		t.Errorf("formatted output too short: %d chars", len(formatted))
	}
	if !containsStr(formatted, "GALA INTERPRETATION") {
		t.Error("should contain header")
	}
}

func TestInterpretBarrenUniverse(t *testing.T) {
	cfg := me.NewConfiguration("5d")
	cfg.Set("spatial_dimensions", me.IntVal(5))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(5))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))

	d := destiny.ComputeInProcess(cfg)
	interp := Interpret(d)

	if !containsStr(interp.Summary, "barren") {
		t.Errorf("5D should be barren, got: %s", interp.Summary)
	}
	if len(interp.Recommendations) == 0 {
		t.Error("barren universe should have recommendations")
	}
	// Should recommend reducing dimensions
	found := false
	for _, r := range interp.Recommendations {
		if containsStr(r, "Reduce") {
			found = true
		}
	}
	if !found {
		t.Error("should recommend reducing dimensions")
	}
}

func TestInterpretAllJudges(t *testing.T) {
	cfg := me.NewConfiguration("standard")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(7))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))

	d := destiny.ComputeInProcess(cfg)
	interp := Interpret(d)

	for _, j := range interp.Judgments {
		if j.Comment == "" {
			t.Errorf("judge %d has empty comment", j.JudgeID)
		}
		if j.JudgeName == "" {
			t.Errorf("judge %d has empty name", j.JudgeID)
		}
	}
}

func containsStr(s, sub string) bool {
	return len(s) >= len(sub) && (s == sub || len(s) > 0 && findSubstr(s, sub))
}

func findSubstr(s, sub string) bool {
	for i := 0; i <= len(s)-len(sub); i++ {
		if s[i:i+len(sub)] == sub {
			return true
		}
	}
	return false
}
