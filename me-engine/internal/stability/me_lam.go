// Package stability implements the me-lam equilibrium monitoring
// in the Go layer, mirroring the igi-gal Rust module's computations.
//
// This package computes the me-lam index from live system metrics
// and determines restoring actions for the mingling boundary.
package stability

import "math"

// Components holds the five me-lam input signals.
type Components struct {
	E float64 // Exploration efficiency [0,1].
	D float64 // Discovery rate [0,1].
	N float64 // Novelty distribution [0,1].
	C float64 // Convergence signal [0,1].
	I float64 // Integrity signal [0,1].
}

// AsSlice returns the five components as a slice.
func (c *Components) AsSlice() [5]float64 {
	return [5]float64{c.E, c.D, c.N, c.C, c.I}
}

// MinComponent returns the name and value of the weakest signal.
func (c *Components) MinComponent() (string, float64) {
	arr := c.AsSlice()
	names := [5]string{"E", "D", "N", "C", "I"}
	minIdx := 0
	for i := 1; i < 5; i++ {
		if arr[i] < arr[minIdx] {
			minIdx = i
		}
	}
	return names[minIdx], arr[minIdx]
}

// ComputeMeLam implements the v4.1 dual-path formula.
//
//	M = F^(1/3) * H^(2/3)
//	F = min(E, D, N, C, I)
//	H = geometric_mean(E, D, N, C, I)
func ComputeMeLam(c *Components) float64 {
	arr := c.AsSlice()

	// Floor: minimum component.
	floor := arr[0]
	for _, v := range arr[1:] {
		if v < floor {
			floor = v
		}
	}

	// Product for geometric mean.
	product := 1.0
	for _, v := range arr {
		product *= v
	}

	// Any zero kills the system.
	if floor <= 0 || product <= 0 {
		return 0
	}

	harmony := math.Pow(product, 1.0/5.0)
	return math.Pow(floor, 1.0/3.0) * math.Pow(harmony, 2.0/3.0)
}

// Status categorizes the me-lam value.
type Status int

const (
	StatusDead       Status = iota // M = 0.
	StatusCrisis                   // M < 0.3.
	StatusStressed                 // M in [0.3, 0.4).
	StatusHealthy                  // M in [0.4, 0.7].
	StatusOverheated               // M in (0.7, 0.8].
	StatusPeak                     // M > 0.8.
)

func (s Status) String() string {
	switch s {
	case StatusDead:
		return "DEAD"
	case StatusCrisis:
		return "CRISIS"
	case StatusStressed:
		return "STRESSED"
	case StatusHealthy:
		return "HEALTHY"
	case StatusOverheated:
		return "OVERHEATED"
	case StatusPeak:
		return "PEAK"
	default:
		return "UNKNOWN"
	}
}

// Classify returns the health status for a me-lam value.
func Classify(meLam float64) Status {
	switch {
	case meLam <= 0:
		return StatusDead
	case meLam < 0.3:
		return StatusCrisis
	case meLam < 0.4:
		return StatusStressed
	case meLam <= 0.7:
		return StatusHealthy
	case meLam <= 0.8:
		return StatusOverheated
	default:
		return StatusPeak
	}
}

// Action describes a targeted restoring intervention.
type Action int

const (
	ActionNone            Action = iota
	ActionTightenMutation        // E is low.
	ActionHeatUp                 // D is low.
	ActionInjectDiversity        // N is low.
	ActionCoolDown               // C is low.
	ActionHaltAndAudit           // I is low.
	ActionDead                   // System is dead.
)

func (a Action) String() string {
	switch a {
	case ActionNone:
		return "none"
	case ActionTightenMutation:
		return "tighten mutations (E low)"
	case ActionHeatUp:
		return "heat up (D low)"
	case ActionInjectDiversity:
		return "inject diversity (N low)"
	case ActionCoolDown:
		return "cool down (C low)"
	case ActionHaltAndAudit:
		return "HALT + audit (I low)"
	case ActionDead:
		return "DEAD (no recovery)"
	default:
		return "unknown"
	}
}

// DetermineAction chooses the appropriate restoring action.
func DetermineAction(c *Components, meLam float64) Action {
	status := Classify(meLam)
	if status == StatusDead {
		return ActionDead
	}
	if status == StatusHealthy {
		return ActionNone
	}

	name, _ := c.MinComponent()
	switch name {
	case "E":
		return ActionTightenMutation
	case "D":
		return ActionHeatUp
	case "N":
		return ActionInjectDiversity
	case "C":
		return ActionCoolDown
	case "I":
		return ActionHaltAndAudit
	default:
		return ActionNone
	}
}
