package me

// Constraint is a rule across several ME. Breaking one is reported, not refused.
type Constraint struct {
	Name    string
	Message string
	Holds   func(values map[string]Value) (bool, error)
}

// Violation names a broken rule.
type Violation struct {
	Name    string
	Message string
}

func (v Violation) String() string { return v.Name + ": " + v.Message }

// AddConstraint adds a rule that Violations checks.
func (r *Registry) AddConstraint(c *Constraint) {
	r.mu.Lock()
	defer r.mu.Unlock()
	r.constraints = append(r.constraints, c)
}

// Violations lists the rules the configuration breaks, in the order they were
// added. A rule that cannot be checked counts as broken.
func (r *Registry) Violations(cfg *Configuration) []Violation {
	r.mu.RLock()
	defer r.mu.RUnlock()
	var out []Violation
	for _, c := range r.constraints {
		holds, err := c.Holds(cfg.Values)
		switch {
		case err != nil:
			out = append(out, Violation{c.Name, "cannot be checked: " + err.Error()})
		case !holds:
			out = append(out, Violation{c.Name, c.Message})
		}
	}
	return out
}
