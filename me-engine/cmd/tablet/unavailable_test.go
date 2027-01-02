package main

import "testing"

func TestCommandsThatCannotDoTheirJobSaySo(t *testing.T) {
	for _, cmd := range []string{"snapshot", "rollback", "export", "pause", "resume"} {
		if unavailable[cmd] == "" {
			t.Errorf("%s has no reason", cmd)
		}
	}
	if unavailable["verify"] != "" {
		t.Error("verify works and must not be refused")
	}
}
