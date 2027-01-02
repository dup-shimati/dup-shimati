package main

import (
	"errors"
	"flag"
	"os"
	"os/exec"
	"strings"
	"testing"
)

// A mistyped --config must not start a new tablet on the defaults.
func TestMissingNamedConfigStops(t *testing.T) {
	if path := os.Getenv("ENGINE_TEST_CONFIG"); path != "" {
		flag.CommandLine = flag.NewFlagSet("me-engine", flag.ExitOnError)
		os.Args = []string{"me-engine", "--config", path}
		main()
		return
	}
	cmd := exec.Command(os.Args[0], "-test.run=^TestMissingNamedConfigStops$")
	cmd.Env = append(os.Environ(), "ENGINE_TEST_CONFIG=absent.toml", "TABLET_PASSPHRASE=")
	cmd.Dir = t.TempDir()
	out, err := cmd.CombinedOutput()
	var exit *exec.ExitError
	if !errors.As(err, &exit) || !strings.Contains(string(out), "absent.toml") {
		t.Errorf("err = %v, output:\n%s", err, out)
	}
}
