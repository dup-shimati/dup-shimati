// Package me provides the ME parameter evaluation engine.
//
// The evaluator resolves the dependency graph concurrently:
// independent ME evaluate in parallel, dependent ME wait for
// their inputs via channels. The topological sort determines
// the execution order.
package me

import (
	"fmt"
	"sync"
)

// Evaluate resolves all computed ME in a configuration.
//
// It walks the dependency graph in topological order, launching
// goroutines for independent ME and using channels to synchronize
// dependent ME. This is the core computation loop.
//
// Returns the number of ME evaluated and any error encountered.
func Evaluate(reg *Registry, cfg *Configuration) (int, error) {
	order, err := reg.EvalOrder()
	if err != nil {
		return 0, fmt.Errorf("eval order failed: %w", err)
	}

	// Channels: each ME publishes its resolved value.
	resolved := make(map[string]chan Value)
	for _, id := range order {
		resolved[id] = make(chan Value, 1)
	}

	var wg sync.WaitGroup
	var mu sync.Mutex
	var evalErr error
	evaluated := 0

	for _, id := range order {
		def, ok := reg.Get(id)
		if !ok {
			continue
		}

		wg.Add(1)
		go func(meID string, meDef *Definition) {
			defer wg.Done()

			// If this ME already has a value and is not computed, just publish it.
			if !meDef.Computed {
				mu.Lock()
				val, exists := cfg.Values[meID]
				mu.Unlock()

				if exists {
					resolved[meID] <- val
					return
				}
				// Use default if not set.
				resolved[meID] <- meDef.Default
				mu.Lock()
				cfg.Values[meID] = meDef.Default
				mu.Unlock()
				return
			}

			// Computed ME: wait for all dependencies.
			deps := make(map[string]Value)
			for _, depID := range meDef.DependsOn {
				ch, ok := resolved[depID]
				if !ok {
					mu.Lock()
					if evalErr == nil {
						evalErr = fmt.Errorf("ME %s depends on unregistered ME %s",
							meID, depID)
					}
					mu.Unlock()
					return
				}
				// Wait for dependency to resolve.
				depVal := <-ch
				deps[depID] = depVal
				// Re-publish so other dependents can also read it.
				// (channels are consumed on read, so we need to re-send)
				ch <- depVal
			}

			// Execute effect function.
			if meDef.Effect == nil {
				mu.Lock()
				if evalErr == nil {
					evalErr = fmt.Errorf("ME %s is computed but has no effect function", meID)
				}
				mu.Unlock()
				return
			}

			val, fidelity := meDef.Effect(deps)

			mu.Lock()
			cfg.Values[meID] = val
			cfg.Fidelities[meID] = fidelity
			evaluated++
			mu.Unlock()

			resolved[meID] <- val
		}(id, def)
	}

	wg.Wait()

	if evalErr != nil {
		return evaluated, evalErr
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
