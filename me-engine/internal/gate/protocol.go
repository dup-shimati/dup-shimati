// Package gate implements the Seven Gates Protocol from
// "Inanna's Descent to the Netherworld."
//
// Each gate strips one layer of abstraction. At the bottom,
// the holder faces raw ME values and the Annuna judges.
//
// Gate 1 (shugurra/crown):    Sovereignty view
// Gate 2 (lapis beads/neck):  Communication/naming
// Gate 3 (double strand):     Duality/dependencies
// Gate 4 (breastplate):       Protection/validation
// Gate 5 (gold ring):         Binding/commitment
// Gate 6 (measuring rod):     Measurement/computation
// Gate 7 (royal robe):        Identity/existence (raw substrate)
//
// Below Gate 7: Annuna judges (seven validators)
package gate

import (
	"fmt"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// Number represents a gate level (1-7).
// 0 = above all gates (An.ki, full view).
// 8 = below all gates (Annuna, naked judgment).
type Number uint8

const (
	AnKi    Number = 0 // Above all gates - full narrative view.
	Gate1   Number = 1 // Shugurra (crown) - sovereignty removed.
	Gate2   Number = 2 // Lapis beads - communication removed.
	Gate3   Number = 3 // Double strand - dependency view removed.
	Gate4   Number = 4 // Breastplate - validation removed.
	Gate5   Number = 5 // Gold ring - commitment view removed.
	Gate6   Number = 6 // Measuring rod - computation removed.
	Gate7   Number = 7 // Royal robe - identity stripped.
	Annuna  Number = 8 // Below all gates - naked before judges.
)

// Name returns the Sumerian name and item for this gate.
func (g Number) Name() string {
	switch g {
	case AnKi:
		return "An.ki (Heaven-Earth) - full view"
	case Gate1:
		return "Gate 1: Shugurra (Crown of the Steppe)"
	case Gate2:
		return "Gate 2: Lapis Beads (Small Stones)"
	case Gate3:
		return "Gate 3: Double Strand (Twin Beads)"
	case Gate4:
		return "Gate 4: Breastplate (Come, Man, Come!)"
	case Gate5:
		return "Gate 5: Gold Ring"
	case Gate6:
		return "Gate 6: Lapis Measuring Rod and Line"
	case Gate7:
		return "Gate 7: Royal Robe (Pala Garment)"
	case Annuna:
		return "Annuna - The Seven Judges"
	default:
		return fmt.Sprintf("Gate %d (unknown)", g)
	}
}

// Item returns what is removed at this gate.
func (g Number) Item() string {
	switch g {
	case Gate1:
		return "shugurra"
	case Gate2:
		return "lapis beads"
	case Gate3:
		return "double strand"
	case Gate4:
		return "breastplate"
	case Gate5:
		return "gold ring"
	case Gate6:
		return "measuring rod"
	case Gate7:
		return "royal robe"
	default:
		return ""
	}
}

// View represents what is visible at a given gate level.
type View struct {
	Gate       Number
	ME         map[string]me.Value      // ME values visible at this level.
	Computed   map[string]me.Value      // Computed values (stripped progressively).
	Fidelity   map[string]me.Fidelity   // Fidelity tags (stripped at Gate 6).
	Labels     map[string]string        // Human-readable labels (stripped at Gate 2).
	Narrative  string                   // Summary narrative (stripped at Gate 1).
}

// Project creates a View at the specified gate level from a full configuration.
//
// Each gate strips one layer:
//   Gate 1: Narrative summary removed.
//   Gate 2: Human-readable labels removed.
//   Gate 3: Dependency information removed (ME shown flat, no relationships).
//   Gate 4: Constraint validation indicators removed (no pass/fail markers).
//   Gate 5: Decree signature/authority metadata removed.
//   Gate 6: Fidelity tags and computed values removed.
//   Gate 7: All remaining abstraction removed. Only raw ME key-value pairs.
//   Annuna: Raw ME + judgment results.
func Project(
	cfg *me.Configuration,
	reg *me.Registry,
	gateLevel Number,
	narrative string,
) View {
	v := View{
		Gate:      gateLevel,
		ME:        make(map[string]me.Value),
		Computed:  make(map[string]me.Value),
		Fidelity:  make(map[string]me.Fidelity),
		Labels:    make(map[string]string),
		Narrative: narrative,
	}

	// Copy all ME values.
	for id, val := range cfg.Values {
		def, ok := reg.Get(id)
		if !ok {
			continue
		}
		if def.Computed {
			v.Computed[id] = val
		} else {
			v.ME[id] = val
		}
		if fid, ok := cfg.Fidelities[id]; ok {
			v.Fidelity[id] = fid
		}
		v.Labels[id] = def.Description
	}

	// Progressive stripping.
	if gateLevel >= Gate1 {
		v.Narrative = "" // Crown removed: no narrative.
	}
	if gateLevel >= Gate2 {
		v.Labels = nil // Beads removed: no human labels.
	}
	if gateLevel >= Gate3 {
		// Strand removed: flatten dependencies (already flat in this view).
		// In a richer implementation, this would hide dependency arrows.
	}
	if gateLevel >= Gate4 {
		// Breastplate removed: no validation indicators.
		// (Constraint pass/fail markers would be stripped here.)
	}
	if gateLevel >= Gate5 {
		// Ring removed: no authority/signature metadata.
	}
	if gateLevel >= Gate6 {
		v.Computed = nil  // Measuring rod removed: no computed values.
		v.Fidelity = nil  // No fidelity tags.
	}
	if gateLevel >= Gate7 {
		// Robe removed: only raw ME key-value pairs remain.
		// (Already the case after Gate 6 stripping.)
	}

	return v
}

// Session tracks a holder's current gate position.
type Session struct {
	CurrentGate Number
	Locked      bool // If true, gate traversal is disabled (ZIKU).
}

// NewSession creates a session at the surface (An.ki).
func NewSession() *Session {
	return &Session{
		CurrentGate: AnKi,
		Locked:      false,
	}
}

// Descend moves one gate deeper (ASARE operation).
func (s *Session) Descend() error {
	if s.Locked {
		return fmt.Errorf("gate position is locked (ZIKU active)")
	}
	if s.CurrentGate >= Annuna {
		return fmt.Errorf("already at the deepest level (Annuna)")
	}
	s.CurrentGate++
	return nil
}

// Ascend moves one gate higher (NEBERU operation).
func (s *Session) Ascend() error {
	if s.Locked {
		return fmt.Errorf("gate position is locked (ZIKU active)")
	}
	if s.CurrentGate == AnKi {
		return fmt.Errorf("already at the surface (An.ki)")
	}
	s.CurrentGate--
	return nil
}

// JumpTo moves directly to a specific gate (TUTU operation).
func (s *Session) JumpTo(gate Number) error {
	if s.Locked {
		return fmt.Errorf("gate position is locked (ZIKU active)")
	}
	if gate > Annuna {
		return fmt.Errorf("invalid gate level: %d", gate)
	}
	s.CurrentGate = gate
	return nil
}

// Lock prevents gate traversal (ZIKU operation).
func (s *Session) Lock() {
	s.Locked = true
}

// Unlock re-enables gate traversal.
func (s *Session) Unlock() {
	s.Locked = false
}

// AnnunaJudge represents one of the seven validators.
type AnnunaJudge struct {
	ID          int    // 1-7
	Name        string // Descriptive name.
	Description string
	Check       func(cfg *me.Configuration) bool
}

// DefaultAnnunaJudges returns the seven validators from the v3 spec.
func DefaultAnnunaJudges() [7]AnnunaJudge {
	return [7]AnnunaJudge{
		{
			ID: 1, Name: "Mathematical Consistency",
			Description: "No contradictions in ME values.",
			Check: func(cfg *me.Configuration) bool {
				// Total dimensions must be positive.
				spatial := cfg.GetInt("spatial_dimensions", 0)
				temporal := cfg.GetInt("temporal_dimensions", 0)
				compact := cfg.GetInt("compact_dimensions", 0)
				return spatial+temporal+compact >= 1
			},
		},
		{
			ID: 2, Name: "Physical Realizability",
			Description: "Configuration allows matter to exist.",
			Check: func(cfg *me.Configuration) bool {
				return cfg.GetBool("atomic_binding", false)
			},
		},
		{
			ID: 3, Name: "Structural Stability",
			Description: "Configuration persists in time.",
			Check: func(cfg *me.Configuration) bool {
				return cfg.GetBool("orbital_stability", false)
			},
		},
		{
			ID: 4, Name: "Information Coherence",
			Description: "Information can propagate.",
			Check: func(cfg *me.Configuration) bool {
				// Requires at least 1 temporal dimension.
				return cfg.GetInt("temporal_dimensions", 0) >= 1
			},
		},
		{
			ID: 5, Name: "Entropic Viability",
			Description: "Thermodynamic arrow exists.",
			Check: func(cfg *me.Configuration) bool {
				cost := cfg.GetFloat("thermodynamic_cost", 0)
				return cost > 0 && cost < 100 // Reasonable energy cost.
			},
		},
		{
			ID: 6, Name: "Observability",
			Description: "An observer can exist.",
			Check: func(cfg *me.Configuration) bool {
				return cfg.GetFloat("biological_viability", 0) > 0
			},
		},
		{
			ID: 7, Name: "Self-Consistency",
			Description: "Configuration allows its own description.",
			Check: func(cfg *me.Configuration) bool {
				// A self-consistent universe must support information
				// processing (molecules + computation).
				return cfg.GetBool("molecular_chemistry", false)
			},
		},
	}
}

// RunAnnunaJudgment evaluates all seven judges on a configuration.
// Returns per-judge verdicts and whether all passed.
func RunAnnunaJudgment(cfg *me.Configuration) (verdicts [7]bool, allPassed bool) {
	judges := DefaultAnnunaJudges()
	allPassed = true
	for i, judge := range judges {
		verdicts[i] = judge.Check(cfg)
		if !verdicts[i] {
			allPassed = false
		}
	}
	return
}
