package main

import (
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/bridge"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/config"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/server"
)

// keyCommand runs key-gen and key-show. Both print the key fingerprint.
func keyCommand(w io.Writer, cmd string, cfg *config.TabletConfig, reg *me.Registry, passphrase []byte) error {
	path := cfg.Holder.KeyFile
	_, err := os.Stat(path)
	if err != nil && !errors.Is(err, fs.ErrNotExist) {
		return err
	}
	exists := err == nil

	switch {
	case cmd == "key-show" && !exists:
		return fmt.Errorf("no holder key at %s, create one with tablet key-gen", path)
	case cmd == "key-gen" && exists:
		return fmt.Errorf("holder key %s already exists", path)
	case cmd == "key-gen":
		if len(passphrase) == 0 {
			return errors.New("set TABLET_PASSPHRASE to protect the new key")
		}
		// Opening a tablet creates the missing key.
		srv, err := server.NewPersistentTabletServer(reg, cfg.Storage.WALDir, path, passphrase, kdfParams(cfg))
		if err != nil {
			return err
		}
		srv.Close()
	}

	fingerprint, err := bridge.KeyFingerprint(path)
	if err != nil {
		return err
	}
	_, err = fmt.Fprintf(w, "%s %s\n", fingerprint, path)
	return err
}

func kdfParams(cfg *config.TabletConfig) bridge.KdfParams {
	return bridge.KdfParams{
		MemoryKiB: cfg.Crypto.Argon2MemoryKB, Iterations: cfg.Crypto.Argon2Iterations, Lanes: cfg.Crypto.Argon2Parallelism,
	}
}
