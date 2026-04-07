package server

import (
	"fmt"
	"sync"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

func makeLargeTestReg() *me.Registry {
	reg := me.NewRegistry()
	for i := range 20 {
		_ = reg.Register(&me.Definition{
			ID:      fmt.Sprintf("me_%02d", i),
			Domain:  me.DomainInteger,
			Min:     0,
			Max:     100,
			Default: me.IntVal(int64(i + 1)),
		})
	}
	return reg
}

func BenchmarkConcurrentReads(b *testing.B) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()

	b.ResetTimer()
	b.RunParallel(func(pb *testing.PB) {
		for pb.Next() {
			s.ReadState()
		}
	})
}

func BenchmarkConcurrentSetMe(b *testing.B) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()

	b.ResetTimer()
	b.RunParallel(func(pb *testing.PB) {
		i := 0
		for pb.Next() {
			i++
			v := int64(i%25) + 1 // Stay within [1, 26]
			_ = s.SetMe("spatial_dimensions", me.IntVal(v))
		}
	})
}

func BenchmarkRapidGateTraversal(b *testing.B) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()

	b.ResetTimer()
	for b.Loop() {
		s.TraverseGate("descend", 0)
		s.TraverseGate("ascend", 0)
	}
}

func BenchmarkLargeConfigurationEvaluation(b *testing.B) {
	s := NewTabletServer(makeLargeTestReg())
	defer s.Close()

	// Set all 20 ME to a valid value.
	for i := range 20 {
		_ = s.SetMe(fmt.Sprintf("me_%02d", i), me.IntVal(int64(i+1)))
	}

	b.ResetTimer()
	i := 0
	for b.Loop() {
		i++
		_ = s.SetMe("me_00", me.IntVal(int64(i%100)+1))
	}
}

func BenchmarkHealthCheck(b *testing.B) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()

	b.ResetTimer()
	b.RunParallel(func(pb *testing.PB) {
		for pb.Next() {
			s.HealthCheck()
		}
	})
}

func BenchmarkMixedReadWrite(b *testing.B) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()

	b.ResetTimer()
	b.RunParallel(func(pb *testing.PB) {
		i := 0
		for pb.Next() {
			i++
			if i%10 == 0 {
				// 10% writes.
				v := int64(i%25) + 1
				_ = s.SetMe("spatial_dimensions", me.IntVal(v))
			} else {
				// 90% reads.
				s.ReadState()
			}
		}
	})
}

func TestConcurrentSafety(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()

	var wg sync.WaitGroup

	// 10 writers.
	for range 10 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for j := range 100 {
				v := int64(j%25) + 1
				_ = s.SetMe("spatial_dimensions", me.IntVal(v))
			}
		}()
	}

	// 100 readers.
	for range 100 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 100 {
				s.ReadState()
				s.HealthCheck()
				s.Sequence()
			}
		}()
	}

	wg.Wait()

	// After all goroutines complete, server should still be usable.
	if err := s.SetMe("spatial_dimensions", me.IntVal(3)); err != nil {
		t.Fatalf("server not usable after concurrent access: %v", err)
	}
}

func TestConcurrentGateTraversal(t *testing.T) {
	s := NewTabletServer(makeTestReg())
	defer s.Close()

	var wg sync.WaitGroup

	for range 20 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 50 {
				s.TraverseGate("descend", 0)
				s.TraverseGate("ascend", 0)
			}
		}()
	}

	wg.Wait()
}
