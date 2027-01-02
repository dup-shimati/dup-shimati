package main

import (
	"errors"
	"fmt"
	"io"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/server"
)

// verifyCommand reports the check that opening a persisted tablet performs:
// every decree's hash, parent link, sequence and signature. A damaged log does
// not open, so reaching this point with a log means it passed.
func verifyCommand(w io.Writer, srv *server.TabletServer) error {
	if !srv.IsPersisted() {
		return errors.New("nothing was checked: set TABLET_PASSPHRASE to open and check the log")
	}
	_, err := fmt.Fprintf(w, "log verified: %d decrees, hashes, order and signatures intact\n", srv.HealthCheck().DecreeCount)
	return err
}
