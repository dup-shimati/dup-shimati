package main

import (
	"errors"
	"fmt"
	"io"
	"path/filepath"
	"strings"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/server"
)

// verifyCommand reports the check that opening a persisted tablet performs:
// every decree's hash, parent link, sequence and signature. A damaged log does
// not open, but two things do and must not pass here: a log whose tail was cut
// on open, which leaves a .torn copy, and an empty log. Nothing anchors the
// length of the log, so records removed at a boundary still go unnoticed.
func verifyCommand(w io.Writer, srv *server.TabletServer, walDir string) error {
	if !srv.IsPersisted() {
		return errors.New("nothing was checked: set TABLET_PASSPHRASE to open and check the log")
	}
	cut, err := filepath.Glob(filepath.Join(walDir, "*.torn*"))
	if err != nil {
		return err
	}
	if len(cut) > 0 {
		return fmt.Errorf("records were cut from the end of the log, inspect and then move away: %s", strings.Join(cut, ", "))
	}
	count := srv.HealthCheck().DecreeCount
	if count == 0 {
		return errors.New("nothing to check: the log is empty")
	}
	_, err = fmt.Fprintf(w, "checked %d decrees: hashes, order and signatures match\nrecords removed from the end would not show, compare the count with your last one\n", count)
	return err
}
