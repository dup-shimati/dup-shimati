// Package loader reads ME-IR JSON files produced by the Emesh compiler
// and builds a me.Registry that the ME engine can evaluate.
//
// This bridges the Emesh DSL (.me files) to the Go runtime:
//
//	.me file -> [Rust: parse + codegen] -> ME-IR.json -> [Go: loader] -> me.Registry
package loader

import (
	"encoding/json"
	"fmt"
	"os"
	"slices"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// MeIR is the top-level intermediate representation from the Emesh compiler.
type MeIR struct {
	Domains []DomainIR `json:"domains"`
}

// DomainIR is a domain containing ME definitions and constraints.
type DomainIR struct {
	Name        string         `json:"name"`
	MeDefs      []MeDefIR      `json:"me_defs"`
	Constraints []ConstraintIR `json:"constraints"`
}

// MeDefIR is a single ME definition from the compiler.
type MeDefIR struct {
	ID           string   `json:"id"`
	Type         string   `json:"type"`
	Min          *float64 `json:"min"`
	Max          *float64 `json:"max"`
	MinInclusive *bool    `json:"min_inclusive"`
	MaxInclusive *bool    `json:"max_inclusive"`
	EnumValues   []string `json:"enum_values"`
	DefaultInt   *int64   `json:"default_int"`
	DefaultFloat *float64 `json:"default_float"`
	DefaultBool  *bool    `json:"default_bool"`
	DefaultStr   *string  `json:"default_str"`
	Computed     bool     `json:"computed"`
	DependsOn    []string `json:"depends_on"`
	Fidelity     *string  `json:"fidelity"`
	Description  *string  `json:"description"`
	Immutable    bool     `json:"immutable"`

	EffectBytecode []InstructionIR `json:"effect_bytecode"`
}

// ConstraintIR is a constraint definition from the compiler.
type ConstraintIR struct {
	Name             string   `json:"name"`
	AppliesTo        []string `json:"applies_to"`
	ViolationMessage *string  `json:"violation_message"`

	InvariantBytecode []InstructionIR `json:"invariant_bytecode"`
}

// LoadFromFile reads a ME-IR JSON file and builds a me.Registry.
func LoadFromFile(path string) (*me.Registry, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("read %s: %w", path, err)
	}
	return LoadFromJSON(data)
}

// LoadFromJSON parses ME-IR JSON bytes and builds a me.Registry.
func LoadFromJSON(data []byte) (*me.Registry, error) {
	defs, err := Definitions(data)
	if err != nil {
		return nil, err
	}
	reg := me.NewRegistry()
	for _, def := range defs {
		if err := reg.Register(def); err != nil {
			return nil, fmt.Errorf("register %s: %w", def.ID, err)
		}
	}
	if err := AddConstraints(reg, data); err != nil {
		return nil, err
	}
	return reg, nil
}

// AddConstraints reads the constraints into a registry that already holds the
// ME they name.
func AddConstraints(reg *me.Registry, data []byte) error {
	var ir MeIR
	if err := json.Unmarshal(data, &ir); err != nil {
		return fmt.Errorf("parse ME-IR: %w", err)
	}
	for _, domain := range ir.Domains {
		for _, c := range domain.Constraints {
			constraint, err := convertConstraint(reg, c)
			if err != nil {
				return fmt.Errorf("domain %s, constraint %s: %w", domain.Name, c.Name, err)
			}
			reg.AddConstraint(constraint)
		}
	}
	return nil
}

func convertConstraint(reg *me.Registry, ir ConstraintIR) (*me.Constraint, error) {
	inputs := make([]*me.Definition, 0, len(ir.AppliesTo))
	for _, id := range ir.AppliesTo {
		def, ok := reg.Get(id)
		if !ok {
			return nil, fmt.Errorf("unknown ME %s", id)
		}
		inputs = append(inputs, def)
	}
	// This also rejects a name the compiler could not resolve.
	if err := checkRule(ir.InvariantBytecode, ir.AppliesTo); err != nil {
		return nil, err
	}
	message := ir.Name
	if ir.ViolationMessage != nil {
		message = *ir.ViolationMessage
	}
	holds := func(values map[string]me.Value) (bool, error) {
		deps := make(map[string]me.Value, len(inputs))
		for _, def := range inputs {
			v, ok := values[def.ID]
			if !ok {
				return false, fmt.Errorf("no value for %s", def.ID)
			}
			if def.Domain == me.DomainEnum {
				v = me.IntVal(int64(slices.Index(def.EnumValues, v.Str)))
			}
			deps[def.ID] = v
		}
		result, err := run(ir.InvariantBytecode, deps)
		return result != 0, err
	}
	return &me.Constraint{Name: ir.Name, Message: message, Holds: holds}, nil
}

// Definitions parses ME-IR JSON into definitions, in the order they appear.
func Definitions(data []byte) ([]*me.Definition, error) {
	var ir MeIR
	if err := json.Unmarshal(data, &ir); err != nil {
		return nil, fmt.Errorf("parse ME-IR: %w", err)
	}

	var defs []*me.Definition
	for _, domain := range ir.Domains {
		for _, meDef := range domain.MeDefs {
			def, err := convertMeDef(&meDef)
			if err != nil {
				return nil, fmt.Errorf("domain %s, ME %s: %w", domain.Name, meDef.ID, err)
			}
			defs = append(defs, def)
		}
	}
	return defs, nil
}

func convertMeDef(ir *MeDefIR) (*me.Definition, error) {
	def := &me.Definition{
		ID:        ir.ID,
		Computed:  ir.Computed,
		DependsOn: ir.DependsOn,
	}

	if ir.Description != nil {
		def.Description = *ir.Description
	}

	// A missing flag means the bound is part of the range.
	def.MinExclusive = ir.MinInclusive != nil && !*ir.MinInclusive
	def.MaxExclusive = ir.MaxInclusive != nil && !*ir.MaxInclusive

	// Type mapping
	switch ir.Type {
	case "integer":
		def.Domain = me.DomainInteger
		if ir.Min != nil {
			def.Min = *ir.Min
		}
		if ir.Max != nil {
			def.Max = *ir.Max
		}
	case "float64":
		def.Domain = me.DomainFloat
		if ir.Min != nil {
			def.Min = *ir.Min
		}
		if ir.Max != nil {
			def.Max = *ir.Max
		}
	case "boolean":
		def.Domain = me.DomainBoolean
	case "enum":
		def.Domain = me.DomainEnum
		def.EnumValues = ir.EnumValues
	default:
		def.Domain = me.DomainFloat // fallback
	}

	// Default value
	if ir.DefaultInt != nil {
		def.Default = me.IntVal(*ir.DefaultInt)
	} else if ir.DefaultFloat != nil {
		def.Default = me.FloatVal(*ir.DefaultFloat)
	} else if ir.DefaultBool != nil {
		def.Default = me.BoolVal(*ir.DefaultBool)
	} else if ir.DefaultStr != nil {
		def.Default = me.EnumVal(*ir.DefaultStr)
	}

	if ir.EffectBytecode != nil {
		if err := checkRule(ir.EffectBytecode, ir.DependsOn); err != nil {
			return nil, err
		}
		fidelity := me.FidelityExact
		if ir.Fidelity != nil {
			switch *ir.Fidelity {
			case "NUMERICAL":
				fidelity = me.FidelityNumerical
			case "SCALING":
				fidelity = me.FidelityScaling
			case "SURROGATE":
				fidelity = me.FidelitySurrogate
			}
		}
		def.Effect = effect(def, ir.EffectBytecode, fidelity, ir.Min != nil && ir.Max != nil)
	}

	return def, nil
}

// LoadFromString parses ME-IR from a JSON string (convenience for tests).
func LoadFromString(jsonStr string) (*me.Registry, error) {
	return LoadFromJSON([]byte(jsonStr))
}
