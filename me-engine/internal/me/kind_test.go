package me

import (
	"strings"
	"testing"
)

// The type errors reach the holder, so they name the type.
func TestTypeErrorNamesTheKind(t *testing.T) {
	def := &Definition{ID: "x", Domain: DomainInteger, Max: 10}
	err := def.Validate(FloatVal(1))
	if err == nil || !strings.HasSuffix(err.Error(), "expected integer, got float") {
		t.Errorf("error = %v", err)
	}
}
