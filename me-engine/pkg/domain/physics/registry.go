// Package physics registers the dimensional physics ME catalog.
//
// This is the Go equivalent of emesh/stdlib/physics.me.
// Until the Emesh compiler is operational, ME are registered
// programmatically here.
package physics

import (
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// RegisterAll registers all physics domain ME into the registry.
func RegisterAll(reg *me.Registry) error {
	defs := []*me.Definition{
		// GROUP 1: Fundamental Structure (nam-en)
		{
			ID: "spatial_dimensions", Name: "Spatial Dimensions",
			Group: 1, Domain: me.DomainInteger,
			Min: 1, Max: 26, Default: me.IntVal(3),
			Description: "Number of large spatial dimensions",
		},
		{
			ID: "temporal_dimensions", Name: "Temporal Dimensions",
			Group: 1, Domain: me.DomainInteger,
			Min: 0, Max: 3, Default: me.IntVal(1),
			Description: "Number of temporal dimensions",
		},
		{
			ID: "compact_dimensions", Name: "Compact Dimensions",
			Group: 1, Domain: me.DomainInteger,
			Min: 0, Max: 22, Default: me.IntVal(7),
			DependsOn:   []string{"spatial_dimensions"},
			Description: "Number of compactified dimensions",
		},
		{
			ID: "compact_radius_meters", Name: "Compact Radius",
			Group: 1, Domain: me.DomainFloat,
			Min: 0, Max: 1e-3, Default: me.FloatVal(1.616e-35),
			Description: "Compactification radius in meters",
		},
		{
			ID: "compact_topology", Name: "Compact Topology",
			Group: 1, Domain: me.DomainEnum,
			EnumValues:  []string{"calabi_yau_3", "g2_holonomy", "spin7", "toroidal", "orbifold", "custom"},
			Default:     me.EnumVal("g2_holonomy"),
			DependsOn:   []string{"compact_dimensions"},
			Description: "Topology of compactified dimensions",
		},

		// GROUP 2: Force Laws (nam-gal)
		{
			ID: "gravity_coupling", Name: "Gravitational Coupling",
			Group: 2, Domain: me.DomainFloat,
			Min: 0, Max: 1, Default: me.FloatVal(5.9e-39),
			Description: "Gravitational coupling constant",
		},
		{
			ID: "em_coupling", Name: "EM Fine Structure",
			Group: 2, Domain: me.DomainFloat,
			Min: 0, Max: 1, Default: me.FloatVal(7.297e-3),
			Description: "Electromagnetic fine structure constant",
		},
		{
			ID: "strong_coupling", Name: "Strong Coupling",
			Group: 2, Domain: me.DomainFloat,
			Min: 0, Max: 2, Default: me.FloatVal(0.118),
			Description: "Strong force coupling at Z mass scale",
		},
		{
			ID: "weak_coupling", Name: "Weak Coupling",
			Group: 2, Domain: me.DomainFloat,
			Min: 0, Max: 1, Default: me.FloatVal(1.166e-5),
			Description: "Weak force Fermi constant",
		},
		{
			ID: "force_law_exponent", Name: "Force Law Exponent",
			Group: 2, Domain: me.DomainFloat, Computed: true,
			DependsOn: []string{"spatial_dimensions"},
			Effect: func(deps map[string]me.Value) (me.Value, me.Fidelity) {
				d := deps["spatial_dimensions"].AsFloat64()
				return me.FloatVal(d - 1), me.FidelityExact
			},
			Description: "Gravitational force radial exponent (d-1)",
		},

		// GROUP 3: Stability (nam-shub)
		{
			ID: "orbital_stability", Name: "Orbital Stability",
			Group: 3, Domain: me.DomainBoolean, Computed: true,
			DependsOn: []string{"spatial_dimensions"},
			Effect: func(deps map[string]me.Value) (me.Value, me.Fidelity) {
				d := deps["spatial_dimensions"].Int
				return me.BoolVal(d <= 3), me.FidelityExact
			},
			Description: "Whether stable closed orbits can exist (Bertrand's theorem)",
		},
		{
			ID: "atomic_binding", Name: "Atomic Binding",
			Group: 3, Domain: me.DomainBoolean, Computed: true,
			DependsOn: []string{"spatial_dimensions"},
			Effect: func(deps map[string]me.Value) (me.Value, me.Fidelity) {
				d := deps["spatial_dimensions"].Int
				return me.BoolVal(d <= 3), me.FidelityExact
			},
			Description: "Whether atoms have bound electron states (Ehrenfest 1917)",
		},
		{
			ID: "stellar_formation", Name: "Stellar Formation",
			Group: 3, Domain: me.DomainBoolean, Computed: true,
			DependsOn: []string{"spatial_dimensions", "gravity_coupling"},
			Effect: func(deps map[string]me.Value) (me.Value, me.Fidelity) {
				d := deps["spatial_dimensions"].Int
				g := deps["gravity_coupling"].Float
				return me.BoolVal(d <= 3 && g > 0), me.FidelityExact
			},
			Description: "Whether stars can form and persist",
		},
		{
			ID: "molecular_chemistry", Name: "Molecular Chemistry",
			Group: 3, Domain: me.DomainBoolean, Computed: true,
			DependsOn: []string{"atomic_binding", "em_coupling"},
			Effect: func(deps map[string]me.Value) (me.Value, me.Fidelity) {
				ab := deps["atomic_binding"].Bool
				em := deps["em_coupling"].Float
				return me.BoolVal(ab && em > 1e-5), me.FidelityExact
			},
			Description: "Whether stable molecules can form",
		},

		// GROUP 4: Thermodynamics (nam-nir)
		{
			ID: "thermodynamic_cost", Name: "Thermodynamic Cost",
			Group: 4, Domain: me.DomainFloat, Computed: true,
			DependsOn: []string{"spatial_dimensions", "compact_dimensions"},
			Effect: func(deps map[string]me.Value) (me.Value, me.Fidelity) {
				s := deps["spatial_dimensions"].AsFloat64()
				c := deps["compact_dimensions"].AsFloat64()
				return me.FloatVal((s + c) / 10.0), me.FidelityExact
			},
			Description: "Energy cost multiplier relative to 3+7 baseline",
		},

		// GROUP 6: Biological Viability (nam-lu2-ulu3)
		{
			ID: "biological_viability", Name: "Biological Viability",
			Group: 6, Domain: me.DomainFloat, Computed: true,
			DependsOn: []string{"molecular_chemistry", "stellar_formation", "thermodynamic_cost"},
			Effect: func(deps map[string]me.Value) (me.Value, me.Fidelity) {
				mc := deps["molecular_chemistry"].Bool
				sf := deps["stellar_formation"].Bool
				tc := deps["thermodynamic_cost"].Float
				if !mc || !sf {
					return me.FloatVal(0), me.FidelityScaling
				}
				// Simplified: viability decreases with thermodynamic cost.
				v := 1.0 / tc
				if v > 1.0 {
					v = 1.0
				}
				return me.FloatVal(v), me.FidelityScaling
			},
			Description: "Composite biological viability score [0-1]",
		},
		{
			ID: "lifespan_scaling", Name: "Lifespan Scaling",
			Group: 6, Domain: me.DomainFloat, Computed: true,
			DependsOn: []string{"biological_viability", "thermodynamic_cost"},
			Effect: func(deps map[string]me.Value) (me.Value, me.Fidelity) {
				bv := deps["biological_viability"].Float
				tc := deps["thermodynamic_cost"].Float
				if bv <= 0 || tc <= 0 {
					return me.FloatVal(0), me.FidelityScaling
				}
				return me.FloatVal(bv / tc), me.FidelityScaling
			},
			Description: "Lifespan scaling relative to 3+1 baseline",
		},
	}

	for _, def := range defs {
		if err := reg.Register(def); err != nil {
			return err
		}
	}
	return nil
}
