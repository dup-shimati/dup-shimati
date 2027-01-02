package main

import (
	"io"
	"os"
	"strings"
	"testing"
)

func TestUsageDoesNotOfferUnavailableCommands(t *testing.T) {
	r, w, err := os.Pipe()
	if err != nil {
		t.Fatal(err)
	}
	stdout := os.Stdout
	os.Stdout = w
	printUsage()
	os.Stdout = stdout
	w.Close()
	usage, err := io.ReadAll(r)
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range strings.Split(string(usage), "\n") {
		fields := strings.Fields(line)
		if len(fields) == 0 || unavailable[fields[0]] == "" {
			continue
		}
		if !strings.Contains(line, "not built") && !strings.Contains(line, "no effect") {
			t.Errorf("usage offers it as working: %q", line)
		}
	}
}
