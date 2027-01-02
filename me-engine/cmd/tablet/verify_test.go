//go:build cgo

package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/server"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
)

func TestVerifyReportsOnlyWhatWasChecked(t *testing.T) {
	reg := me.NewRegistry()
	if err := physics.RegisterAll(reg); err != nil {
		t.Fatal(err)
	}
	var out strings.Builder

	err := verifyCommand(&out, server.NewTabletServer(reg), t.TempDir())
	if err == nil || !strings.Contains(err.Error(), "nothing was checked") || out.Len() != 0 {
		t.Errorf("without a log: %q, %v", out.String(), err)
	}

	dir := t.TempDir()
	wal := filepath.Join(dir, "wal")
	srv, err := server.NewPersistentTabletServer(reg, wal, filepath.Join(dir, "key"), []byte("pass"))
	if err != nil {
		t.Fatal(err)
	}
	defer srv.Close()

	// A log with nothing in it may have been emptied or removed.
	if err := verifyCommand(&out, srv, wal); err == nil || !strings.Contains(err.Error(), "empty") {
		t.Errorf("empty log: %q, %v", out.String(), err)
	}
	for _, d := range []int64{4, 5} {
		if err := srv.SetMe("spatial_dimensions", me.IntVal(d)); err != nil {
			t.Fatal(err)
		}
	}
	if err := verifyCommand(&out, srv, wal); err != nil || !strings.Contains(out.String(), "2 decrees") {
		t.Errorf("with a log: %q, %v", out.String(), err)
	}

	// Opening cuts a half-written tail and keeps a copy. That is not a pass.
	if err := os.WriteFile(filepath.Join(wal, "segment_000000.wal.torn"), nil, 0o600); err != nil {
		t.Fatal(err)
	}
	out.Reset()
	if err := verifyCommand(&out, srv, wal); err == nil || !strings.Contains(err.Error(), "segment_000000.wal.torn") || out.Len() != 0 {
		t.Errorf("after a cut: %q, %v", out.String(), err)
	}
}
