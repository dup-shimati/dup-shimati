package main

import (
	"io"
	"os"
	"strings"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/operations"
)

func TestResultPrintsBrokenRules(t *testing.T) {
	r, w, err := os.Pipe()
	if err != nil {
		t.Fatal(err)
	}
	stdout := os.Stdout
	os.Stdout = w
	defer func() { os.Stdout = stdout }()

	printResult("ASARU (Set)", operations.Response{OK: true, Warnings: []me.Violation{{Name: "a_rule", Message: "broken"}}})

	w.Close()
	out, err := io.ReadAll(r)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(out), "[WARN] a_rule: broken\n") {
		t.Errorf("output = %q", out)
	}
}
