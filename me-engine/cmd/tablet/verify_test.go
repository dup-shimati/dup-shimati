//go:build cgo

package main

import (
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

	err := verifyCommand(&out, server.NewTabletServer(reg))
	if err == nil || !strings.Contains(err.Error(), "nothing was checked") || out.Len() != 0 {
		t.Errorf("without a log: %q, %v", out.String(), err)
	}

	dir := t.TempDir()
	srv, err := server.NewPersistentTabletServer(reg, filepath.Join(dir, "wal"), filepath.Join(dir, "key"), []byte("pass"))
	if err != nil {
		t.Fatal(err)
	}
	defer srv.Close()
	for _, d := range []int64{4, 5} {
		if err := srv.SetMe("spatial_dimensions", me.IntVal(d)); err != nil {
			t.Fatal(err)
		}
	}
	if err := verifyCommand(&out, srv); err != nil || !strings.Contains(out.String(), "2 decrees") {
		t.Errorf("with a log: %q, %v", out.String(), err)
	}
}
