package main

import (
	"errors"
	"os"
	"os/exec"
	"strings"
	"testing"
)

// Scripts read the exit code, so a [FAIL] result must not exit 0.
func TestFailedCommandExitsNonZero(t *testing.T) {
	if args := os.Getenv("TABLET_TEST_ARGS"); args != "" {
		os.Args = append([]string{"tablet"}, strings.Fields(args)...)
		main()
		return
	}
	for args, want := range map[string]int{
		"get spatial_dimensions":    0,
		"get nope":                  1,
		"set spatial_dimensions 99": 1,
	} {
		cmd := exec.Command(os.Args[0], "-test.run=^TestFailedCommandExitsNonZero$")
		cmd.Env = append(os.Environ(), "TABLET_TEST_ARGS="+args, "TABLET_PASSPHRASE=")
		cmd.Dir = t.TempDir()
		err := cmd.Run()
		got := 0
		var exit *exec.ExitError
		if errors.As(err, &exit) {
			got = exit.ExitCode()
		} else if err != nil {
			t.Fatal(err)
		}
		if got != want {
			t.Errorf("tablet %s: exit %d, want %d", args, got, want)
		}
	}
}
