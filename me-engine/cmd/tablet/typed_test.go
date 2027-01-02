package main

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// "1" is a valid way to write the decimal 1.0.
func TestWholeNumberForADecimalSetting(t *testing.T) {
	decimal := &me.Definition{Domain: me.DomainFloat}
	if v := typed(decimal, parseValue("1")); v != me.FloatVal(1) {
		t.Errorf("decimal got %+v", v)
	}
	whole := &me.Definition{Domain: me.DomainInteger}
	if v := typed(whole, parseValue("1")); v != me.IntVal(1) {
		t.Errorf("integer got %+v", v)
	}
	if v := typed(nil, parseValue("1")); v != me.IntVal(1) {
		t.Errorf("unknown got %+v", v)
	}
}
