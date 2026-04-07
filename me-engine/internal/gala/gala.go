// Package gala provides natural language interpretation of destiny results.
//
// Named after the gala priests of Sumerian temples who sang laments
// and interpreted divine messages. GALA does not use live LLM calls;
// instead it uses structured templates mapped to physics results and
// Annuna judge outcomes to produce human-readable interpretations.
//
// This is a deterministic, auditable interpretation layer - the same
// destiny result always produces the same interpretation.
package gala

import (
	"fmt"
	"strings"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/destiny"
)

// Interpretation is a structured natural language reading of a destiny.
type Interpretation struct {
	// One-line summary.
	Summary string
	// Per-aspect explanations.
	Aspects []Aspect
	// Annuna judge commentary.
	Judgments []JudgmentComment
	// Overall assessment.
	Assessment string
	// Recommendations for the holder.
	Recommendations []string
}

// Aspect is a single interpreted aspect of the destiny.
type Aspect struct {
	Name        string
	Value       string
	Explanation string
	Fidelity    string // "EXACT", "SCALING", etc.
}

// JudgmentComment is an Annuna judge's interpreted verdict.
type JudgmentComment struct {
	JudgeID   int
	JudgeName string
	Passed    bool
	Comment   string
}

// Interpret produces a natural language reading of a destiny result.
func Interpret(d *destiny.Result) *Interpretation {
	interp := &Interpretation{}

	// Summary
	if d.AllAnnunaPassed && d.OverallViability > 0.5 {
		interp.Summary = fmt.Sprintf("A viable universe. Overall viability %.1f%% - life can emerge and persist.", d.OverallViability*100)
	} else if d.AllAnnunaPassed {
		interp.Summary = fmt.Sprintf("A marginally viable universe (%.1f%%). Life is possible but precarious.", d.OverallViability*100)
	} else {
		failed := 0
		for _, v := range d.AnnunaVerdicts {
			if !v.Passed {
				failed++
			}
		}
		interp.Summary = fmt.Sprintf("A barren universe. %d of 7 Annuna judges rejected this configuration.", failed)
	}

	// Aspects
	interp.Aspects = []Aspect{
		{
			Name: "Orbital Stability", Value: boolStr(d.OrbitalStability), Fidelity: "EXACT",
			Explanation: interpretOrbital(d),
		},
		{
			Name: "Atomic Binding", Value: boolStr(d.AtomicBinding), Fidelity: "EXACT",
			Explanation: interpretAtomic(d),
		},
		{
			Name: "Force Law", Value: fmt.Sprintf("r^(-%.0f)", d.ForceLawExponent), Fidelity: "EXACT",
			Explanation: interpretForceLaw(d),
		},
		{
			Name: "Thermodynamic Cost", Value: fmt.Sprintf("%.2fx baseline", d.ThermoCost), Fidelity: "EXACT",
			Explanation: interpretThermoCost(d),
		},
		{
			Name: "Biological Viability", Value: fmt.Sprintf("%.1f%%", d.BioViability*100), Fidelity: "SCALING",
			Explanation: interpretBioViability(d),
		},
		{
			Name: "DNA Stability", Value: fmt.Sprintf("%.1f%%", d.DNAStability*100), Fidelity: "SCALING",
			Explanation: interpretDNA(d),
		},
	}

	// Judgments
	for _, v := range d.AnnunaVerdicts {
		interp.Judgments = append(interp.Judgments, JudgmentComment{
			JudgeID:   v.JudgeID,
			JudgeName: v.JudgeName,
			Passed:    v.Passed,
			Comment:   interpretJudge(v),
		})
	}

	// Assessment
	interp.Assessment = generateAssessment(d)

	// Recommendations
	interp.Recommendations = generateRecommendations(d)

	return interp
}

// Format produces a human-readable multi-line string.
func (i *Interpretation) Format() string {
	var b strings.Builder

	b.WriteString("=== GALA INTERPRETATION ===\n\n")
	b.WriteString(i.Summary)
	b.WriteString("\n\n")

	b.WriteString("--- Aspects ---\n")
	for _, a := range i.Aspects {
		b.WriteString(fmt.Sprintf("  %s: %s [%s]\n", a.Name, a.Value, a.Fidelity))
		b.WriteString(fmt.Sprintf("    %s\n", a.Explanation))
	}

	b.WriteString("\n--- Annuna Judgment ---\n")
	for _, j := range i.Judgments {
		mark := "PASS"
		if !j.Passed {
			mark = "FAIL"
		}
		b.WriteString(fmt.Sprintf("  Judge %d (%s): %s\n", j.JudgeID, j.JudgeName, mark))
		b.WriteString(fmt.Sprintf("    %s\n", j.Comment))
	}

	b.WriteString(fmt.Sprintf("\n--- Assessment ---\n  %s\n", i.Assessment))

	if len(i.Recommendations) > 0 {
		b.WriteString("\n--- Recommendations ---\n")
		for _, r := range i.Recommendations {
			b.WriteString(fmt.Sprintf("  - %s\n", r))
		}
	}

	return b.String()
}

// --- Template Functions ---

func interpretOrbital(d *destiny.Result) string {
	if d.OrbitalStability {
		return "Bertrand's theorem confirms stable closed orbits exist under the inverse-square force law. Planets can orbit stars."
	}
	return "Bertrand's theorem prohibits stable closed orbits in this dimensionality. The force law exponent does not permit planetary systems."
}

func interpretAtomic(d *destiny.Result) string {
	if d.AtomicBinding {
		return "The Schrodinger equation for a Coulomb potential admits bound states. Hydrogen-like atoms can form."
	}
	return "The centrifugal barrier in this dimensionality prevents electron capture. No atoms can form - matter exists only as free particles."
}

func interpretForceLaw(d *destiny.Result) string {
	if d.ForceLawExponent == 2.0 {
		return "The familiar inverse-square law (Gauss's law in 3 spatial dimensions). Gravity and electromagnetism fall off as 1/r^2."
	}
	return fmt.Sprintf("In this dimensionality, forces fall off as 1/r^%.0f (Gauss's law generalized). This fundamentally alters orbital mechanics.", d.ForceLawExponent)
}

func interpretThermoCost(d *destiny.Result) string {
	if d.ThermoCost == 1.0 {
		return "Identical to the 3+7 M-theory baseline. Each degree of freedom contributes the same energy as in our universe."
	} else if d.ThermoCost > 1.0 {
		return fmt.Sprintf("%.0f%% more energy required per particle than baseline. Biology must work harder to maintain order.", (d.ThermoCost-1)*100)
	}
	return fmt.Sprintf("%.0f%% less energy required than baseline. Biology would be more energy-efficient.", (1-d.ThermoCost)*100)
}

func interpretBioViability(d *destiny.Result) string {
	if d.BioViability > 0.7 {
		return "Strong biological viability. Complex multicellular life is expected to emerge given sufficient time."
	} else if d.BioViability > 0.3 {
		return "Marginal biological viability. Simple life may arise but complex organisms face thermodynamic challenges."
	} else if d.BioViability > 0 {
		return "Extremely low biological viability. Only the simplest self-replicating systems might persist."
	}
	return "Zero biological viability. The physical laws of this universe do not support life as we understand it."
}

func interpretDNA(d *destiny.Result) string {
	if d.DNAStability > 0.8 {
		return "DNA-like information storage molecules are structurally stable. The double helix geometry is supported."
	} else if d.DNAStability > 0 {
		return "Information storage molecules exist but are less stable than terrestrial DNA. Alternative biochemistries may dominate."
	}
	return "No DNA-like structures can form. Information storage for heredity requires a completely different mechanism."
}

func interpretJudge(v destiny.AnnunaVerdict) string {
	if v.Passed {
		switch v.JudgeID {
		case 1:
			return "The configuration is mathematically self-consistent."
		case 2:
			return "Physical matter can exist in bound states."
		case 3:
			return "Gravitational structures (stars, planets) can persist."
		case 4:
			return "Information can propagate through time - causality holds."
		case 5:
			return "The thermodynamic arrow of time exists. Entropy increases."
		case 6:
			return "Observers can emerge to perceive this universe."
		case 7:
			return "The universe can contain systems complex enough to describe itself."
		}
	} else {
		switch v.JudgeID {
		case 1:
			return "FATAL: The dimensionality is degenerate - not enough degrees of freedom for a consistent physics."
		case 2:
			return "FATAL: No atoms. Electrons cannot be bound to nuclei. Only free quarks and leptons exist."
		case 3:
			return "FATAL: No stable orbits. Stars cannot retain planets. Planetary systems collapse or fly apart."
		case 4:
			return "FATAL: No temporal dimension. Without time, there is no causality, no change, no life."
		case 5:
			return "FATAL: Thermodynamic cost is outside viable bounds. Energy constraints prevent organized structure."
		case 6:
			return "FATAL: No biological viability. Observers cannot emerge in this universe."
		case 7:
			return "FATAL: No molecular chemistry. The universe cannot support information processing at any level."
		}
	}
	return v.Reason
}

func generateAssessment(d *destiny.Result) string {
	if d.OverallViability > 0.7 {
		return "This configuration closely resembles our own universe. It supports the full chain from atoms to molecules to cells to consciousness."
	} else if d.OverallViability > 0.3 {
		return "A universe where life is possible but struggles. The deviation from baseline physics imposes costs that biology must overcome."
	} else if d.OverallViability > 0 {
		return "A hostile universe where only the most resilient forms of organization can persist. Consciousness may be impossible."
	} else if d.AllAnnunaPassed {
		return "A universe that passes all structural tests but lacks the conditions for biological life."
	}
	return "A fundamentally barren universe. The laws of physics in this configuration do not support the emergence of complexity."
}

func generateRecommendations(d *destiny.Result) []string {
	var recs []string

	if !d.OrbitalStability {
		recs = append(recs, "Reduce spatial dimensions to 3 or fewer for stable orbits (Bertrand's theorem).")
	}
	if !d.AtomicBinding {
		recs = append(recs, "Reduce spatial dimensions to 3 or fewer for bound atomic states (Ehrenfest, 1917).")
	}
	if d.ThermoCost > 2.0 {
		recs = append(recs, "Reduce total dimensions to lower thermodynamic cost (equipartition theorem).")
	}
	if d.BioViability == 0 && d.MolecularChem {
		recs = append(recs, "Molecular chemistry exists but biology fails. Consider tuning coupling constants.")
	}
	if d.BioViability > 0 && d.BioViability < 0.5 {
		recs = append(recs, "Biological viability is marginal. Explore compact dimension topology variations.")
	}
	if len(recs) == 0 && d.OverallViability > 0.7 {
		recs = append(recs, "Configuration is near-optimal. Explore sensitivity of coupling constants for fine-tuning insights.")
	}

	return recs
}

func boolStr(b bool) string {
	if b {
		return "YES"
	}
	return "NO"
}
