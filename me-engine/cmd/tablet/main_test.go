package main

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

func TestParseValueInteger(t *testing.T) {
	v := parseValue("42")
	if v.Kind != me.DomainInteger {
		t.Errorf("expected integer, got kind %v", v.Kind)
	}
	if v.Int != 42 {
		t.Errorf("expected 42, got %d", v.Int)
	}
}

func TestParseValueNegativeInteger(t *testing.T) {
	v := parseValue("-7")
	if v.Kind != me.DomainInteger {
		t.Errorf("expected integer, got kind %v", v.Kind)
	}
	if v.Int != -7 {
		t.Errorf("expected -7, got %d", v.Int)
	}
}

func TestParseValueFloat(t *testing.T) {
	v := parseValue("3.14")
	if v.Kind != me.DomainFloat {
		t.Errorf("expected float, got kind %v", v.Kind)
	}
	diff := v.Float - 3.14
	if diff < 0 {
		diff = -diff
	}
	if diff > 1e-9 {
		t.Errorf("expected 3.14, got %f", v.Float)
	}
}

func TestParseValueScientificNotation(t *testing.T) {
	v := parseValue("5.9e-39")
	if v.Kind != me.DomainFloat {
		t.Errorf("expected float, got kind %v", v.Kind)
	}
	if v.Float != 5.9e-39 {
		t.Errorf("expected 5.9e-39, got %e", v.Float)
	}
}

func TestParseValueBoolTrue(t *testing.T) {
	v := parseValue("true")
	if v.Kind != me.DomainBoolean {
		t.Errorf("expected boolean, got kind %v", v.Kind)
	}
	if !v.Bool {
		t.Error("expected true")
	}
}

func TestParseValueBoolFalse(t *testing.T) {
	v := parseValue("false")
	if v.Kind != me.DomainBoolean {
		t.Errorf("expected boolean, got kind %v", v.Kind)
	}
	if v.Bool {
		t.Error("expected false")
	}
}

func TestParseValueEnumString(t *testing.T) {
	v := parseValue("g2_holonomy")
	if v.Kind != me.DomainEnum {
		t.Errorf("expected enum, got kind %v", v.Kind)
	}
	if v.Str != "g2_holonomy" {
		t.Errorf("expected %q, got %q", "g2_holonomy", v.Str)
	}
}

func TestParseValueEnumStringAnotherValue(t *testing.T) {
	v := parseValue("calabi_yau_3")
	if v.Kind != me.DomainEnum {
		t.Errorf("expected enum, got kind %v", v.Kind)
	}
	if v.Str != "calabi_yau_3" {
		t.Errorf("expected %q, got %q", "calabi_yau_3", v.Str)
	}
}

func TestParseValueZero(t *testing.T) {
	v := parseValue("0")
	if v.Kind != me.DomainInteger {
		t.Errorf("expected integer, got kind %v", v.Kind)
	}
	if v.Int != 0 {
		t.Errorf("expected 0, got %d", v.Int)
	}
}

func TestParseValueLargeInteger(t *testing.T) {
	v := parseValue("9999999999")
	if v.Kind != me.DomainInteger {
		t.Errorf("expected integer, got kind %v", v.Kind)
	}
	if v.Int != 9999999999 {
		t.Errorf("expected 9999999999, got %d", v.Int)
	}
}

func TestParseValuePrioritizesIntOverFloat(t *testing.T) {
	// "3" should be parsed as int, not float.
	v := parseValue("3")
	if v.Kind != me.DomainInteger {
		t.Errorf("'3' should parse as integer, got kind %v", v.Kind)
	}
}

func TestParseValueNegativeFloat(t *testing.T) {
	v := parseValue("-0.5")
	if v.Kind != me.DomainFloat {
		t.Errorf("expected float, got kind %v", v.Kind)
	}
	diff := v.Float - (-0.5)
	if diff < 0 {
		diff = -diff
	}
	if diff > 1e-9 {
		t.Errorf("expected -0.5, got %f", v.Float)
	}
}

func TestParseValueNonNumericString(t *testing.T) {
	// Strings that are not "true", "false", int, or float should become enum values.
	for _, s := range []string{"toroidal", "custom", "hello_world"} {
		v := parseValue(s)
		if v.Kind != me.DomainEnum {
			t.Errorf("parseValue(%q) = kind %v, want enum", s, v.Kind)
		}
		if v.Str != s {
			t.Errorf("parseValue(%q).Str = %q", s, v.Str)
		}
	}
}
