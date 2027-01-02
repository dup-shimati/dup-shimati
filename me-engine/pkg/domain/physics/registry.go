// Package physics registers the ME of the physics domain.
//
// The definitions and their rules come from emesh/stdlib/physics.me. The
// compiled form in physics.json is embedded; a test in emesh/compiler fails
// when it falls behind the source.
package physics

import (
	_ "embed"
	"fmt"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/loader"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

//go:embed physics.json
var compiled []byte

// groups follows the GROUP headings in physics.me, which the compiled form
// does not carry. Gate stripping depends on it.
var groups = map[int][]string{
	1: {"spatial_dimensions", "temporal_dimensions", "compact_dimensions", "total_dimensions", "compact_radius_meters", "compact_topology"},
	2: {"gravity_coupling", "em_coupling", "strong_coupling", "weak_coupling", "force_law_exponent"},
	3: {"orbital_stability", "atomic_binding", "stellar_formation", "molecular_chemistry"},
	4: {"thermodynamic_cost", "degrees_of_freedom_per_particle"},
	5: {"planck_length", "planck_bridge_orders", "proton_tunneling_rate"},
	6: {"dna_stability", "synaptic_efficiency", "biological_viability", "lifespan_scaling"},
}

// RegisterAll registers all physics domain ME definitions into the registry.
func RegisterAll(reg *me.Registry) error {
	defs, err := loader.Definitions(compiled)
	if err != nil {
		return fmt.Errorf("physics rules: %w", err)
	}
	group := make(map[string]int, len(defs))
	for g, ids := range groups {
		for _, id := range ids {
			group[id] = g
		}
	}
	for _, def := range defs {
		def.Group = group[def.ID]
		if err := reg.Register(def); err != nil {
			return err
		}
	}
	if err := loader.AddConstraints(reg, compiled); err != nil {
		return fmt.Errorf("physics rules: %w", err)
	}
	return nil
}
