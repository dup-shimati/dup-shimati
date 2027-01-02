// Package me defines the core ME (divine power) parameter system.
//
// Each ME is a configurable parameter with a typed domain,
// constraints, dependencies, and an effect function. The ME
// engine evaluates configurations by resolving dependency graphs
// concurrently using goroutines and channels.
package me

import (
	"fmt"
	"math"
	"slices"
	"sync"
)

// DomainKind identifies the type of a ME's value space.
type DomainKind int

const (
	DomainInteger  DomainKind = iota // Bounded integer range.
	DomainFloat                      // Bounded float64 range.
	DomainBoolean                    // true/false.
	DomainEnum                       // Named set of values.
	DomainComputed                   // Derived from other ME (read-only).
)

// String names the kind as the error messages use it.
func (k DomainKind) String() string {
	switch k {
	case DomainInteger:
		return "integer"
	case DomainFloat:
		return "float"
	case DomainBoolean:
		return "boolean"
	case DomainEnum:
		return "enum"
	case DomainComputed:
		return "computed"
	}
	return "unknown"
}

// Value is a polymorphic ME value matching Apsu's MeValue.
type Value struct {
	Kind  DomainKind
	Int   int64
	Float float64
	Bool  bool
	Str   string // For enum values.
}

// IntVal creates an integer Value.
func IntVal(v int64) Value { return Value{Kind: DomainInteger, Int: v} }

// FloatVal creates a float Value.
func FloatVal(v float64) Value { return Value{Kind: DomainFloat, Float: v} }

// BoolVal creates a boolean Value.
func BoolVal(v bool) Value { return Value{Kind: DomainBoolean, Bool: v} }

// EnumVal creates an enum Value.
func EnumVal(v string) Value { return Value{Kind: DomainEnum, Str: v} }

// AsFloat64 converts any numeric Value to float64 for computation.
func (v Value) AsFloat64() float64 {
	switch v.Kind {
	case DomainInteger:
		return float64(v.Int)
	case DomainFloat:
		return v.Float
	case DomainBoolean:
		if v.Bool {
			return 1.0
		}
		return 0.0
	default:
		return math.NaN()
	}
}

// String returns a human-readable representation.
func (v Value) String() string {
	switch v.Kind {
	case DomainInteger:
		return fmt.Sprintf("%d", v.Int)
	case DomainFloat:
		return fmt.Sprintf("%.6g", v.Float)
	case DomainBoolean:
		return fmt.Sprintf("%t", v.Bool)
	case DomainEnum:
		return v.Str
	default:
		return "<unknown>"
	}
}

// Fidelity indicates the trustworthiness of a computed value.
type Fidelity int

const (
	FidelityExact     Fidelity = iota // Analytical, closed-form result.
	FidelityNumerical                 // Numerical PDE solution with error bounds.
	FidelityScaling                   // Scaling law with confidence interval.
	FidelitySurrogate                 // ML surrogate estimate (Phase 3).
)

// EffectFunc computes a ME's value from its dependencies.
// The input map contains all resolved dependency values.
// Returns the computed value and its fidelity tier, or why it has no value.
type EffectFunc func(deps map[string]Value) (Value, Fidelity, error)

// Definition describes a single ME parameter.
type Definition struct {
	// Unique identifier (e.g., "spatial_dimensions").
	ID string
	// Human-readable name.
	Name string
	// Which group (1-15, matching Inanna/Enki structure).
	Group int
	// Value domain kind.
	Domain DomainKind
	// For integer/float: min/max bounds.
	Min float64
	Max float64
	// Whether the bound itself is outside the range.
	MinExclusive bool
	MaxExclusive bool
	// For enum: valid values.
	EnumValues []string
	// Default value.
	Default Value
	// Whether this ME is computed (read-only, derived).
	Computed bool
	// IDs of ME this depends on.
	DependsOn []string
	// Effect function (for computed ME).
	Effect EffectFunc
	// Description.
	Description string
}

// Validate checks if a value is within this ME's domain.
func (d *Definition) Validate(v Value) error {
	switch d.Domain {
	case DomainInteger:
		if v.Kind != DomainInteger {
			return fmt.Errorf("ME %s: expected integer, got %v", d.ID, v.Kind)
		}
		if !d.inRange(float64(v.Int)) {
			open, end := d.brackets()
			return fmt.Errorf("ME %s: value %d outside range %s%.0f, %.0f%s",
				d.ID, v.Int, open, d.Min, d.Max, end)
		}
	case DomainFloat:
		if v.Kind != DomainFloat {
			return fmt.Errorf("ME %s: expected float, got %v", d.ID, v.Kind)
		}
		if !d.inRange(v.Float) {
			open, end := d.brackets()
			return fmt.Errorf("ME %s: value %g outside range %s%g, %g%s",
				d.ID, v.Float, open, d.Min, d.Max, end)
		}
	case DomainBoolean:
		if v.Kind != DomainBoolean {
			return fmt.Errorf("ME %s: expected boolean, got %v", d.ID, v.Kind)
		}
	case DomainEnum:
		if v.Kind != DomainEnum {
			return fmt.Errorf("ME %s: expected enum, got %v", d.ID, v.Kind)
		}
		found := slices.Contains(d.EnumValues, v.Str)
		if !found {
			return fmt.Errorf("ME %s: invalid enum value %q", d.ID, v.Str)
		}
	}
	return nil
}

// Configuration is a complete, validated set of ME values.
type Configuration struct {
	// Unique ID for this configuration.
	ID string
	// ME values: me_id -> value.
	Values map[string]Value
	// Whether all dependencies have been resolved.
	Resolved bool
	// Fidelity per computed ME.
	Fidelities map[string]Fidelity
}

// NewConfiguration creates an empty configuration.
func NewConfiguration(id string) *Configuration {
	return &Configuration{
		ID:         id,
		Values:     make(map[string]Value),
		Fidelities: make(map[string]Fidelity),
	}
}

// Set assigns a value to a ME in this configuration.
func (c *Configuration) Set(meID string, val Value) {
	c.Values[meID] = val
	c.Resolved = false // Dependencies need re-evaluation.
}

// Get retrieves a ME value, returning (value, exists).
func (c *Configuration) Get(meID string) (Value, bool) {
	v, ok := c.Values[meID]
	return v, ok
}

// GetInt retrieves an integer ME value with a default fallback.
func (c *Configuration) GetInt(meID string, def int64) int64 {
	v, ok := c.Values[meID]
	if !ok {
		return def
	}
	switch v.Kind {
	case DomainInteger:
		return v.Int
	case DomainFloat:
		return int64(v.Float)
	default:
		return def
	}
}

// GetFloat retrieves a float ME value with a default fallback.
func (c *Configuration) GetFloat(meID string, def float64) float64 {
	v, ok := c.Values[meID]
	if !ok {
		return def
	}
	switch v.Kind {
	case DomainFloat:
		return v.Float
	case DomainInteger:
		return float64(v.Int)
	default:
		return def
	}
}

// GetBool retrieves a boolean ME value with a default fallback.
func (c *Configuration) GetBool(meID string, def bool) bool {
	v, ok := c.Values[meID]
	if !ok {
		return def
	}
	if v.Kind == DomainBoolean {
		return v.Bool
	}
	return def
}

// GetString retrieves an enum/string ME value with a default fallback.
func (c *Configuration) GetString(meID string, def string) string {
	v, ok := c.Values[meID]
	if !ok {
		return def
	}
	if v.Kind == DomainEnum {
		return v.Str
	}
	return def
}

// Registry holds all known ME definitions and resolves dependencies.
type Registry struct {
	mu          sync.RWMutex
	definitions map[string]*Definition
	// Topological order for evaluation (computed on registration).
	evalOrder   []string
	constraints []*Constraint
}

// NewRegistry creates an empty ME registry.
func NewRegistry() *Registry {
	return &Registry{
		definitions: make(map[string]*Definition),
	}
}

// Register adds a ME definition to the registry.
func (r *Registry) Register(def *Definition) error {
	r.mu.Lock()
	defer r.mu.Unlock()

	if _, exists := r.definitions[def.ID]; exists {
		return fmt.Errorf("ME %s already registered", def.ID)
	}

	r.definitions[def.ID] = def
	// Invalidate cached eval order.
	r.evalOrder = nil
	return nil
}

// Get retrieves a ME definition by ID.
func (r *Registry) Get(id string) (*Definition, bool) {
	r.mu.RLock()
	defer r.mu.RUnlock()
	d, ok := r.definitions[id]
	return d, ok
}

// Count returns the number of registered ME.
func (r *Registry) Count() int {
	r.mu.RLock()
	defer r.mu.RUnlock()
	return len(r.definitions)
}

// IDs returns all registered ME IDs.
func (r *Registry) IDs() []string {
	r.mu.RLock()
	defer r.mu.RUnlock()
	ids := make([]string, 0, len(r.definitions))
	for id := range r.definitions {
		ids = append(ids, id)
	}
	return ids
}

// EvalOrder returns the topological evaluation order.
// Computed ME are ordered so that dependencies are evaluated first.
func (r *Registry) EvalOrder() ([]string, error) {
	r.mu.Lock()
	defer r.mu.Unlock()

	if r.evalOrder != nil {
		return r.evalOrder, nil
	}

	order, err := topoSort(r.definitions)
	if err != nil {
		return nil, err
	}
	r.evalOrder = order
	return order, nil
}

// topoSort performs topological sort on the dependency graph.
// Returns an error if a cycle is detected.
func topoSort(defs map[string]*Definition) ([]string, error) {
	// Kahn's algorithm.
	inDegree := make(map[string]int)
	dependents := make(map[string][]string) // who depends on me

	for id := range defs {
		if _, ok := inDegree[id]; !ok {
			inDegree[id] = 0
		}
	}

	for id, def := range defs {
		for _, dep := range def.DependsOn {
			dependents[dep] = append(dependents[dep], id)
			inDegree[id]++
		}
	}

	// Start with ME that have no dependencies.
	queue := make([]string, 0)
	for id, deg := range inDegree {
		if deg == 0 {
			queue = append(queue, id)
		}
	}

	var order []string
	for len(queue) > 0 {
		current := queue[0]
		queue = queue[1:]
		order = append(order, current)

		for _, dependent := range dependents[current] {
			inDegree[dependent]--
			if inDegree[dependent] == 0 {
				queue = append(queue, dependent)
			}
		}
	}

	if len(order) != len(defs) {
		return nil, fmt.Errorf("dependency cycle detected: resolved %d of %d ME",
			len(order), len(defs))
	}

	return order, nil
}

// inRange is false for NaN.
func (d *Definition) inRange(x float64) bool {
	return x >= d.Min && x <= d.Max &&
		!(d.MinExclusive && x == d.Min) && !(d.MaxExclusive && x == d.Max)
}

func (d *Definition) brackets() (string, string) {
	open, end := "[", "]"
	if d.MinExclusive {
		open = "("
	}
	if d.MaxExclusive {
		end = ")"
	}
	return open, end
}
