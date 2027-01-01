package loader

import (
	"strings"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

func rule(instructions string) string {
	return `{"domains":[{"name":"d","me_defs":[
		{"id":"a","type":"integer","default_int":0},
		{"id":"x","type":"float64","computed":true,"depends_on":["a"],"effect_bytecode":[` + instructions + `]}]}]}`
}

const (
	pushOne = `{"op":"PUSH_CONST_F64","operand_f64":1},`
	pushA   = `{"op":"PUSH_ME","operand_str":"a"},`
	store   = `{"op":"STORE_SELF"}`
)

func TestLoadRejectsBadRules(t *testing.T) {
	for name, code := range map[string]string{
		"function call":    `{"op":"CALL","operand_str":"log"}`,
		"unknown opcode":   `{"op":"FOO"}`,
		"undeclared input": `{"op":"PUSH_ME","operand_str":"b"},` + store,
		"backward jump":    pushOne + `{"op":"JMP","operand_usize":0},` + store,
		"jump past end":    `{"op":"JMP","operand_usize":9}`,
		"missing operand":  `{"op":"PUSH_CONST_F64"},` + store,
		"no instructions":  "",
	} {
		if _, err := LoadFromString(rule(code)); err == nil {
			t.Errorf("%s: loaded", name)
		}
	}
}

func TestRuleErrorsReachTheCaller(t *testing.T) {
	for want, code := range map[string]string{
		"division by zero": pushOne + pushA + `{"op":"DIV"},` + store,
		"stack underflow":  `{"op":"ADD"},` + store,
		"stored no value":  `{"op":"HALT"}`,
	} {
		reg, err := LoadFromString(rule(code))
		if err != nil {
			t.Fatalf("%s: %v", want, err)
		}
		_, err = me.Evaluate(reg, me.NewConfiguration("t"))
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("got %v, want %q", err, want)
		}
	}
}
