package destiny

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

func standardConfig() *me.Configuration {
	cfg := me.NewConfiguration("standard-3+1")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(7))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))
	cfg.Set("strong_coupling", me.FloatVal(0.118))
	cfg.Set("weak_coupling", me.FloatVal(1.166e-5))
	return cfg
}

func TestStandard3DPassesAllAnnuna(t *testing.T) {
	result := ComputeInProcess(standardConfig())
	if !result.AllAnnunaPassed {
		for _, v := range result.AnnunaVerdicts {
			if !v.Passed {
				t.Errorf("judge %d (%s) failed", v.JudgeID, v.JudgeName)
			}
		}
	}
	if result.OverallViability <= 0 {
		t.Error("standard config should have positive viability")
	}
}

func TestStandard3DPhysics(t *testing.T) {
	r := ComputeInProcess(standardConfig())
	if !r.OrbitalStability {
		t.Error("3D should have orbital stability")
	}
	if !r.AtomicBinding {
		t.Error("3D should have atomic binding")
	}
	if r.ForceLawExponent != 2.0 {
		t.Errorf("force law should be 2.0, got %f", r.ForceLawExponent)
	}
	if r.DegreesOfFreedom != 6.0 {
		t.Errorf("DOF should be 6.0, got %f", r.DegreesOfFreedom)
	}
	if r.ThermoCost != 1.0 {
		t.Errorf("thermo cost should be 1.0, got %f", r.ThermoCost)
	}
}

func Test5DFailsPhysics(t *testing.T) {
	cfg := me.NewConfiguration("5d")
	cfg.Set("spatial_dimensions", me.IntVal(5))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(5))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))

	r := ComputeInProcess(cfg)
	if r.OrbitalStability {
		t.Error("5D should NOT have orbital stability")
	}
	if r.AtomicBinding {
		t.Error("5D should NOT have atomic binding")
	}
	if r.AllAnnunaPassed {
		t.Error("5D should fail Annuna")
	}
	if r.BioViability > 0 {
		t.Error("5D should have zero bio viability")
	}
}

func TestNoTemporalDimension(t *testing.T) {
	cfg := me.NewConfiguration("no-time")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("temporal_dimensions", me.IntVal(0))
	cfg.Set("compact_dimensions", me.IntVal(7))

	r := ComputeInProcess(cfg)
	if r.AnnunaVerdicts[3].Passed {
		t.Error("judge 4 (Information Coherence) should fail without time")
	}
}

func TestHighDimensionalCost(t *testing.T) {
	cfg := me.NewConfiguration("high-dim")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(17)) // 3+17=20

	r := ComputeInProcess(cfg)
	if r.ThermoCost != 2.0 {
		t.Errorf("expected cost 2.0, got %f", r.ThermoCost)
	}
}

func Test2DLimitedViability(t *testing.T) {
	cfg := me.NewConfiguration("2d")
	cfg.Set("spatial_dimensions", me.IntVal(2))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(0))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))

	r := ComputeInProcess(cfg)
	if !r.OrbitalStability {
		t.Error("2D should have orbital stability (d<=3)")
	}
	if r.DNAStability > 0 {
		t.Error("2D should have zero DNA stability (needs d=3)")
	}
}

func TestConfigToRequest(t *testing.T) {
	cfg := standardConfig()
	req := configToRequest(cfg)
	if req.SpatialDimensions != 3 {
		t.Errorf("expected 3, got %d", req.SpatialDimensions)
	}
	if req.ConfigID != "standard-3+1" {
		t.Errorf("expected standard-3+1, got %s", req.ConfigID)
	}
}
