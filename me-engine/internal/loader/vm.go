package loader

// The ME-byte interpreter for the rules the Emesh compiler emits. Every value
// on the stack is a float64, with booleans as 0 and 1.

import (
	"errors"
	"fmt"
	"math"
	"slices"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// InstructionIR is one compiled instruction.
type InstructionIR struct {
	Op      string   `json:"op"`
	Str     *string  `json:"operand_str"`
	Float   *float64 `json:"operand_f64"`
	Int     *int64   `json:"operand_i64"`
	Bool    *bool    `json:"operand_bool"`
	Address *int     `json:"operand_usize"`
}

var binaryOps = map[string]func(a, b float64) float64{
	"ADD": func(a, b float64) float64 { return a + b },
	"SUB": func(a, b float64) float64 { return a - b },
	"MUL": func(a, b float64) float64 { return a * b },
	"DIV": func(a, b float64) float64 { return a / b },
	"EQ":  func(a, b float64) float64 { return truth(a == b) },
	"NEQ": func(a, b float64) float64 { return truth(a != b) },
	"LT":  func(a, b float64) float64 { return truth(a < b) },
	"GT":  func(a, b float64) float64 { return truth(a > b) },
	"LTE": func(a, b float64) float64 { return truth(a <= b) },
	"GTE": func(a, b float64) float64 { return truth(a >= b) },
	"AND": func(a, b float64) float64 { return truth(a != 0 && b != 0) },
	"OR":  func(a, b float64) float64 { return truth(a != 0 || b != 0) },
}

func truth(b bool) float64 {
	if b {
		return 1
	}
	return 0
}

// checkRule rejects anything run cannot execute, so that a bad rule fails at
// load and not at the first evaluation. Jumps may only go forward, which makes
// every rule terminate.
func checkRule(code []InstructionIR, inputs []string) error {
	if len(code) == 0 {
		return errors.New("no instructions")
	}
	for pc, in := range code {
		var ok bool
		switch in.Op {
		case "PUSH_ME":
			ok = in.Str != nil && slices.Contains(inputs, *in.Str)
		case "PUSH_CONST_F64":
			ok = in.Float != nil
		case "PUSH_CONST_I64":
			ok = in.Int != nil
		case "PUSH_CONST_BOOL":
			ok = in.Bool != nil
		case "JMP", "JMP_IF":
			ok = in.Address != nil && *in.Address > pc && *in.Address <= len(code)
		case "PUSH_SELF", "NOT", "LOG10", "CAST_F64", "CAST_I64", "CAST_BOOL", "STORE_SELF", "HALT":
			ok = true
		default:
			_, ok = binaryOps[in.Op]
		}
		if !ok {
			return fmt.Errorf("instruction %d: cannot run %s", pc, in.Op)
		}
	}
	return nil
}

// run executes a checked rule and returns what it stored.
func run(code []InstructionIR, deps map[string]me.Value) (float64, error) {
	var stack []float64
	var result float64
	stored, underflow := false, false
	push := func(v float64) { stack = append(stack, v) }
	pop := func() float64 {
		if len(stack) == 0 {
			underflow = true
			return 0
		}
		v := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		return v
	}

	for pc := 0; pc < len(code) && !underflow; {
		in := code[pc]
		pc++
		switch in.Op {
		case "PUSH_ME":
			push(deps[*in.Str].AsFloat64())
		case "PUSH_CONST_F64":
			push(*in.Float)
		case "PUSH_CONST_I64":
			push(float64(*in.Int))
		case "PUSH_CONST_BOOL":
			push(truth(*in.Bool))
		case "PUSH_SELF":
			push(result)
		case "NOT":
			push(truth(pop() == 0))
		case "CAST_F64":
			push(pop())
		case "LOG10":
			push(math.Log10(pop()))
		case "CAST_I64":
			push(math.Trunc(pop()))
		case "CAST_BOOL":
			push(truth(pop() != 0))
		case "STORE_SELF":
			result, stored = pop(), true
		case "JMP":
			pc = *in.Address
		case "JMP_IF":
			if pop() != 0 {
				pc = *in.Address
			}
		case "HALT":
			pc = len(code)
		default:
			b, a := pop(), pop()
			if in.Op == "DIV" && b == 0 {
				return 0, errors.New("division by zero")
			}
			push(binaryOps[in.Op](a, b))
		}
	}
	switch {
	case underflow:
		return 0, errors.New("stack underflow")
	case !stored:
		return 0, errors.New("the rule stored no value")
	case math.IsNaN(result) || math.IsInf(result, 0):
		return 0, errors.New("the result is not a finite number")
	}
	return result, nil
}

// effect turns a compiled rule into an evaluator function. The result takes the
// type of the ME and stays inside its declared range.
func effect(def *me.Definition, code []InstructionIR, fidelity me.Fidelity, ranged bool) me.EffectFunc {
	return func(deps map[string]me.Value) (me.Value, me.Fidelity, error) {
		v, err := run(code, deps)
		if err != nil {
			return me.Value{}, fidelity, err
		}
		if ranged {
			v = min(max(v, def.Min), def.Max)
		}
		switch def.Domain {
		case me.DomainBoolean:
			return me.BoolVal(v != 0), fidelity, nil
		case me.DomainInteger:
			return me.IntVal(int64(v)), fidelity, nil
		}
		return me.FloatVal(v), fidelity, nil
	}
}
