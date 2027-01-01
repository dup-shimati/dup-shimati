// Package me provides the ME parameter evaluation engine.
//
// The evaluator resolves the dependency graph in topological order:
// because every ME appears after all of its dependencies, a single
// sequential pass can evaluate each ME with its inputs already resolved.
package me

import (
	"fmt"
)

// Evaluate resolves all computed ME in a configuration.
//
// It walks the dependency graph in topological order. Every dependency of a
// computed ME is resolved earlier in that order, so a single sequential pass
// suffices: each computed ME reads its inputs from the resolved set, runs its
// effect, and publishes its own value for later dependents.
//
// Returns the number of computed ME evaluated and any error encountered.
func Evaluate(reg *Registry, cfg *Configuration) (int, error) {
	order, err := reg.EvalOrder()
	if err != nil {
		return 0, fmt.Errorf("eval order failed: %w", err)
	}

	resolved := make(map[string]Value, len(order))
	evaluated := 0

	for _, id := range order {
		def, ok := reg.Get(id)
		if !ok {
			continue
		}

		// Non-computed ME: use the set value, or fall back to the default.
		if !def.Computed {
			val, exists := cfg.Values[id]
			if !exists {
				val = def.Default
				cfg.Values[id] = val
			}
			resolved[id] = val
			continue
		}

		// Computed ME: gather dependencies (already resolved by topo order).
		deps := make(map[string]Value, len(def.DependsOn))
		for _, depID := range def.DependsOn {
			depVal, ok := resolved[depID]
			if !ok {
				return evaluated, fmt.Errorf("ME %s depends on unregistered ME %s", id, depID)
			}
			deps[depID] = depVal
		}

		if def.Effect == nil {
			return evaluated, fmt.Errorf("ME %s is computed but has no effect function", id)
		}

		val, fidelity, err := def.Effect(deps)
		if err != nil {
			return evaluated, fmt.Errorf("ME %s: %w", id, err)
		}
		cfg.Values[id] = val
		cfg.Fidelities[id] = fidelity
		resolved[id] = val
		evaluated++
	}

	cfg.Resolved = true
	return evaluated, nil
}

// ValidateConfiguration checks all ME values against their domain constraints.
func ValidateConfiguration(reg *Registry, cfg *Configuration) []error {
	var errs []error
	for meID, val := range cfg.Values {
		def, ok := reg.Get(meID)
		if !ok {
			errs = append(errs, fmt.Errorf("unknown ME: %s", meID))
			continue
		}
		if def.Computed {
			continue // Computed ME are validated by their effect functions.
		}
		if err := def.Validate(val); err != nil {
			errs = append(errs, err)
		}
	}
	return errs
}
