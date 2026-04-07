package me_test

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/destiny"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/operations"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/stability"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
)

func setupBench() (*me.Registry, *me.Configuration) {
	reg := me.NewRegistry()
	physics.RegisterAll(reg)
	cfg := me.NewConfiguration("bench")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(7))
	cfg.Set("compact_radius_meters", me.FloatVal(1.616e-35))
	cfg.Set("compact_topology", me.EnumVal("g2_holonomy"))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))
	cfg.Set("strong_coupling", me.FloatVal(0.118))
	cfg.Set("weak_coupling", me.FloatVal(1.166e-5))
	me.Evaluate(reg, cfg)
	return reg, cfg
}

func BenchmarkMEEvaluation(b *testing.B) {
	reg, cfg := setupBench()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		me.Evaluate(reg, cfg)
	}
}

func BenchmarkDestinyComputation(b *testing.B) {
	_, cfg := setupBench()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		destiny.ComputeInProcess(cfg)
	}
}

func BenchmarkOperationsDispatch(b *testing.B) {
	reg, cfg := setupBench()
	disp := operations.NewDispatcher(reg, cfg)
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		disp.Execute(operations.Request{Op: operations.OpAddu})
	}
}

func BenchmarkMeLamComputation(b *testing.B) {
	c := &stability.Components{E: 0.5, D: 0.5, N: 0.5, C: 0.5, I: 1.0}
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		stability.ComputeMeLam(c)
	}
}

func BenchmarkSetMEAndEvaluate(b *testing.B) {
	reg, cfg := setupBench()
	disp := operations.NewDispatcher(reg, cfg)
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		v := me.IntVal(int64(3 + (i % 5)))
		disp.Execute(operations.Request{
			Op: operations.OpAsaru, MeID: "spatial_dimensions", Value: &v,
		})
	}
}
