package loader

import (
	_ "embed"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// semantics.json is compiled from semantics.me. A test in emesh/compiler
// fails when it falls behind the source.
//
//go:embed testdata/semantics.json
var semantics []byte

func TestCompiledSemantics(t *testing.T) {
	reg, err := LoadFromJSON(semantics)
	if err != nil {
		t.Fatal(err)
	}
	cases := []struct {
		x    float64
		n    int64
		flag bool
		want map[string]me.Value
	}{
		{3, 3, true, map[string]me.Value{
			"else_if": me.FloatVal(1), "not_flag": me.BoolVal(false), "negated": me.FloatVal(-3),
			"matched": me.FloatVal(1), "wildcard_first": me.FloatVal(1), "precedence": me.FloatVal(0),
			"scoped_let": me.FloatVal(40),
		}},
		{2, 1, false, map[string]me.Value{
			"else_if": me.FloatVal(2), "not_flag": me.BoolVal(true), "matched": me.FloatVal(9),
			"wildcard_first": me.FloatVal(1), "precedence": me.FloatVal(1),
		}},
		{-1, 4, false, map[string]me.Value{
			"else_if": me.FloatVal(3), "matched": me.FloatVal(2), "scoped_let": me.FloatVal(0),
		}},
	}
	for _, c := range cases {
		cfg := me.NewConfiguration("t")
		cfg.Set("x", me.FloatVal(c.x))
		cfg.Set("n", me.IntVal(c.n))
		cfg.Set("flag", me.BoolVal(c.flag))
		if _, err := me.Evaluate(reg, cfg); err != nil {
			t.Fatal(err)
		}
		for id, want := range c.want {
			if got := cfg.Values[id]; got != want {
				t.Errorf("x=%g n=%d %s = %+v, want %+v", c.x, c.n, id, got, want)
			}
		}
	}
}

// No rule that passes checkRule may crash the interpreter or make it loop.
func FuzzRule(f *testing.F) {
	ops := []string{"PUSH_ME", "PUSH_CONST_F64", "PUSH_SELF", "ADD", "DIV", "NOT", "LOG10", "CAST_I64", "STORE_SELF", "JMP", "JMP_IF", "HALT", "AND", "EQ"}
	f.Add([]byte{1, 1, 8, 2})
	f.Add([]byte{3, 3, 3})
	f.Add([]byte{1, 10, 9, 11})
	f.Fuzz(func(t *testing.T, data []byte) {
		name, one := "a", 1.0
		code := make([]InstructionIR, len(data))
		for i, b := range data {
			target := i + 1 + int(b/16)
			code[i] = InstructionIR{Op: ops[int(b)%len(ops)], Str: &name, Float: &one, Address: &target}
		}
		if checkRule(code, []string{name}) == nil {
			_, _ = run(code, map[string]me.Value{name: me.FloatVal(0)})
		}
	})
}
