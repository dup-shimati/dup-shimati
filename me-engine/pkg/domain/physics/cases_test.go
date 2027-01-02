package physics

import (
	"encoding/json"
	"math"
	"os"
	"slices"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/destiny"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// cases.json is shared with the Kotlin tests, so the implementations cannot
// drift apart unnoticed.
func TestSharedCases(t *testing.T) {
	data, err := os.ReadFile("../../../../emesh/stdlib/cases.json")
	if err != nil {
		t.Fatal(err)
	}
	var cases []struct {
		Name      string         `json:"name"`
		Set       map[string]any `json:"set"`
		Viability float64        `json:"viability"`
		Broken    []string       `json:"broken"`
	}
	if err := json.Unmarshal(data, &cases); err != nil {
		t.Fatal(err)
	}
	reg := me.NewRegistry()
	if err := RegisterAll(reg); err != nil {
		t.Fatal(err)
	}
	for _, c := range cases {
		t.Run(c.Name, func(t *testing.T) {
			cfg := me.NewConfiguration(c.Name)
			for id, v := range c.Set {
				if s, ok := v.(string); ok {
					cfg.Set(id, me.EnumVal(s))
				} else {
					cfg.Set(id, me.IntVal(int64(v.(float64))))
				}
			}
			if _, err := me.Evaluate(reg, cfg); err != nil {
				t.Fatal(err)
			}
			if got := destiny.ComputeInProcess(cfg).OverallViability; math.Abs(got-c.Viability) > 1e-4 {
				t.Errorf("viability = %v, want %v", got, c.Viability)
			}
			var broken []string
			for _, v := range reg.Violations(cfg) {
				broken = append(broken, v.Name)
			}
			if !slices.Equal(broken, c.Broken) && len(broken)+len(c.Broken) > 0 {
				t.Errorf("broken = %v, want %v", broken, c.Broken)
			}
		})
	}
}
