// Package destiny integrates with the Kotlin Destiny Processor.
//
// Communication is via JSON over stdin/stdout of a subprocess.
// The Go side sends a configuration, the Kotlin side computes
// the destiny and returns the result.
//
// This is Option A from the implementation plan (simpler than gRPC).
// Option B (gRPC) replaces this in M5.1.
package destiny

import (
	"bytes"
	"encoding/json"
	"fmt"
	"os/exec"
	"time"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// Request is sent to the Kotlin Destiny Processor.
type Request struct {
	ConfigID           string  `json:"config_id"`
	SpatialDimensions  int64   `json:"spatial_dimensions"`
	TemporalDimensions int64   `json:"temporal_dimensions"`
	CompactDimensions  int64   `json:"compact_dimensions"`
	CompactRadius      float64 `json:"compact_radius"`
	GravityCoupling    float64 `json:"gravity_coupling"`
	EMCoupling         float64 `json:"em_coupling"`
	StrongCoupling     float64 `json:"strong_coupling"`
	WeakCoupling       float64 `json:"weak_coupling"`
}

// Result is the computed destiny from the Kotlin processor.
type Result struct {
	ConfigID string `json:"configuration_id"`

	// Tier 1
	OrbitalStability  bool    `json:"orbital_stability"`
	AtomicBinding     bool    `json:"atomic_binding"`
	StellarFormation  bool    `json:"stellar_formation"`
	MolecularChem     bool    `json:"molecular_chemistry"`
	ThermoCost        float64 `json:"thermodynamic_cost"`
	DegreesOfFreedom  float64 `json:"degrees_of_freedom"`
	ForceLawExponent  float64 `json:"force_law_exponent"`
	PlanckBridge      float64 `json:"planck_bridge_orders"`

	// Tier 3
	DNAStability     float64 `json:"dna_stability"`
	SynapticEff      float64 `json:"synaptic_efficiency"`
	BioViability     float64 `json:"biological_viability"`
	LifespanScaling  float64 `json:"lifespan_scaling"`

	// Annuna
	AnnunaVerdicts  []AnnunaVerdict `json:"annuna_verdicts"`
	AllAnnunaPassed bool            `json:"all_annuna_passed"`

	// Overall
	OverallViability float64 `json:"overall_viability"`
	ComputedAt       string  `json:"computed_at"`
}

// AnnunaVerdict is a single judge's result.
type AnnunaVerdict struct {
	JudgeID   int    `json:"judge_id"`
	JudgeName string `json:"judge_name"`
	Passed    bool   `json:"passed"`
	Reason    string `json:"reason"`
}

// Processor manages the Kotlin destiny subprocess.
type Processor struct {
	// Path to the Kotlin runner (e.g., "./destiny/gradlew run" or compiled JAR).
	Command string
	Args    []string
	// Timeout for subprocess execution.
	Timeout time.Duration
}

// NewProcessor creates a destiny processor with defaults.
func NewProcessor() *Processor {
	return &Processor{
		Command: "java",
		Args:    []string{"-jar", "destiny/build/libs/destiny.jar"},
		Timeout: 30 * time.Second,
	}
}

// NewGradleProcessor creates a processor that uses Gradle to run.
func NewGradleProcessor(destinyDir string) *Processor {
	return &Processor{
		Command: destinyDir + "/gradlew",
		Args:    []string{"--quiet", "run", "--args"},
		Timeout: 60 * time.Second,
	}
}

// Compute sends a configuration to the Kotlin processor and returns the destiny.
func (p *Processor) Compute(cfg *me.Configuration) (*Result, error) {
	req := configToRequest(cfg)

	reqJSON, err := json.Marshal(req)
	if err != nil {
		return nil, fmt.Errorf("marshal request: %w", err)
	}

	// Execute subprocess with JSON on stdin
	cmd := exec.Command(p.Command, append(p.Args, string(reqJSON))...)
	var stdout, stderr bytes.Buffer
	cmd.Stdin = bytes.NewReader(reqJSON)
	cmd.Stdout = &stdout
	cmd.Stderr = &stderr

	// Apply timeout
	if p.Timeout > 0 {
		// Note: exec.CommandContext would be cleaner but requires context
		cmd.WaitDelay = p.Timeout
	}

	if err := cmd.Run(); err != nil {
		return nil, fmt.Errorf("destiny subprocess failed: %w (stderr: %s)", err, stderr.String())
	}

	var result Result
	if err := json.Unmarshal(stdout.Bytes(), &result); err != nil {
		return nil, fmt.Errorf("parse destiny result: %w (raw: %s)", err, stdout.String())
	}

	return &result, nil
}

// ComputeInProcess computes destiny using pure Go (no subprocess).
// This is a fallback when the Kotlin processor is not available.
// It implements Tier 1 exact physics only.
func ComputeInProcess(cfg *me.Configuration) *Result {
	d := cfg.GetInt("spatial_dimensions", 3)
	t := cfg.GetInt("temporal_dimensions", 1)
	c := cfg.GetInt("compact_dimensions", 7)

	orbital := d <= 3
	atomic := d <= 3
	stellar := d <= 3 && cfg.GetFloat("gravity_coupling", 0) > 0
	molecular := atomic && cfg.GetFloat("em_coupling", 0) > 1e-5
	thermoCost := float64(d+c) / 10.0
	dof := float64(d) * float64(d+1) / 2.0
	forceExp := float64(d - 1)

	// Tier 3 (simplified)
	var dna, synaptic, bio, lifespan float64
	if d == 3 && t >= 1 {
		dna = 0.95
		synaptic = 0.85
		if molecular && thermoCost > 0 {
			bio = (dna * synaptic) / thermoCost
			if bio > 1 {
				bio = 1
			}
		}
		if bio > 0 && thermoCost > 0 {
			lifespan = bio / thermoCost
		}
	}

	// Annuna
	verdicts := []AnnunaVerdict{
		{1, "Mathematical Consistency", d+t+c >= 2, ""},
		{2, "Physical Realizability", atomic, ""},
		{3, "Structural Stability", orbital, ""},
		{4, "Information Coherence", t >= 1, ""},
		{5, "Entropic Viability", thermoCost > 0.01 && thermoCost < 100, ""},
		{6, "Observability", bio > 0, ""},
		{7, "Self-Consistency", molecular, ""},
	}
	allPassed := true
	for i := range verdicts {
		if !verdicts[i].Passed {
			allPassed = false
		}
	}

	overall := 0.0
	if orbital && atomic && stellar && molecular {
		overall = bio
	}

	return &Result{
		ConfigID:         cfg.ID,
		OrbitalStability: orbital,
		AtomicBinding:    atomic,
		StellarFormation: stellar,
		MolecularChem:    molecular,
		ThermoCost:       thermoCost,
		DegreesOfFreedom: dof,
		ForceLawExponent: forceExp,
		PlanckBridge:     0, // Requires compact radius
		DNAStability:     dna,
		SynapticEff:      synaptic,
		BioViability:     bio,
		LifespanScaling:  lifespan,
		AnnunaVerdicts:   verdicts,
		AllAnnunaPassed:  allPassed,
		OverallViability: overall,
		ComputedAt:       time.Now().Format(time.RFC3339),
	}
}

func configToRequest(cfg *me.Configuration) Request {
	return Request{
		ConfigID:           cfg.ID,
		SpatialDimensions:  cfg.GetInt("spatial_dimensions", 3),
		TemporalDimensions: cfg.GetInt("temporal_dimensions", 1),
		CompactDimensions:  cfg.GetInt("compact_dimensions", 7),
		CompactRadius:      cfg.GetFloat("compact_radius", 1.616e-35),
		GravityCoupling:    cfg.GetFloat("gravity_coupling", 5.9e-39),
		EMCoupling:         cfg.GetFloat("em_coupling", 7.297e-3),
		StrongCoupling:     cfg.GetFloat("strong_coupling", 0.118),
		WeakCoupling:       cfg.GetFloat("weak_coupling", 1.166e-5),
	}
}
