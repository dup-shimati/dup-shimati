package stability

import (
	"math"
	"testing"
)

func TestBalancedHealthy(t *testing.T) {
	c := &Components{E: 0.7, D: 0.7, N: 0.7, C: 0.7, I: 0.7}
	m := ComputeMeLam(c)
	if math.Abs(m-0.7) > 0.01 {
		t.Errorf("expected ~0.70, got %f", m)
	}
	if Classify(m) != StatusHealthy {
		t.Errorf("expected Healthy, got %s", Classify(m))
	}
}

func TestMonocultureCrisis(t *testing.T) {
	c := &Components{E: 0.9, D: 0.9, N: 0.1, C: 0.1, I: 1.0}
	m := ComputeMeLam(c)
	if m >= 0.3 {
		t.Errorf("expected < 0.30 (crisis), got %f", m)
	}
	if Classify(m) != StatusCrisis {
		t.Errorf("expected Crisis, got %s", Classify(m))
	}
}

func TestSingleZeroIsDead(t *testing.T) {
	c := &Components{E: 0.8, D: 0.8, N: 0.8, C: 0.8, I: 0.0}
	m := ComputeMeLam(c)
	if m != 0 {
		t.Errorf("expected 0 (dead), got %f", m)
	}
	if Classify(m) != StatusDead {
		t.Errorf("expected Dead, got %s", Classify(m))
	}
}

func TestRestoringActionTargetsWeakest(t *testing.T) {
	c := &Components{E: 0.8, D: 0.8, N: 0.1, C: 0.8, I: 0.9}
	m := ComputeMeLam(c)
	action := DetermineAction(c, m)
	if action != ActionInjectDiversity {
		t.Errorf("expected InjectDiversity, got %s", action)
	}
}

func TestHealthyNeedsNoAction(t *testing.T) {
	c := &Components{E: 0.6, D: 0.6, N: 0.6, C: 0.6, I: 0.6}
	m := ComputeMeLam(c)
	action := DetermineAction(c, m)
	if action != ActionNone {
		t.Errorf("expected None, got %s", action)
	}
}

func TestMinComponent(t *testing.T) {
	c := &Components{E: 0.9, D: 0.2, N: 0.5, C: 0.8, I: 0.7}
	name, val := c.MinComponent()
	if name != "D" {
		t.Errorf("expected D, got %s", name)
	}
	if math.Abs(val-0.2) > 0.001 {
		t.Errorf("expected 0.2, got %f", val)
	}
}
