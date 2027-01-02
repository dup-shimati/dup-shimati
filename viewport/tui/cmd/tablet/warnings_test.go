package main

import (
	"strings"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

func TestViewShowsBrokenRules(t *testing.T) {
	m := initialModel()
	if strings.Contains(m.View(), "[WARN]") {
		t.Error("the baseline warns")
	}
	m.config.Set("compact_dimensions", me.IntVal(6))
	if !strings.Contains(m.View(), "[WARN] m_theory_topology") {
		t.Error("no warning for a broken rule")
	}
}
