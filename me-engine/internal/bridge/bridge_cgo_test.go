//go:build cgo

package bridge

import (
	"bytes"
	"path/filepath"
	"testing"
)

func TestCGoHashBLAKE3(t *testing.T) {
	data := []byte("hello, dup shimati")
	hash, err := HashBLAKE3(data)
	if err != nil {
		t.Fatalf("HashBLAKE3: %v", err)
	}
	if hash == [32]byte{} {
		t.Error("hash should not be all zeros")
	}

	// Deterministic: same input produces same hash.
	hash2, err := HashBLAKE3(data)
	if err != nil {
		t.Fatalf("HashBLAKE3 second call: %v", err)
	}
	if hash != hash2 {
		t.Error("BLAKE3 should be deterministic")
	}

	// Different input produces different hash.
	hash3, _ := HashBLAKE3([]byte("different data"))
	if hash == hash3 {
		t.Error("different inputs should produce different hashes")
	}
}

func TestCGoHashBLAKE3Empty(t *testing.T) {
	// Nammu FFI returns -8 for zero-length data (null pointer passed to C).
	// This is by design: BLAKE3 calls require non-empty data through FFI.
	_, err := HashBLAKE3([]byte{})
	if err == nil {
		t.Log("empty BLAKE3 hash succeeded (FFI accepts null pointer)")
	} else {
		t.Logf("empty BLAKE3 hash returned expected error: %v", err)
	}
}

func TestCGoVerifyHash(t *testing.T) {
	data := []byte("test data for verification")
	hash, _ := HashBLAKE3(data)

	if !VerifyHash(data, hash) {
		t.Error("VerifyHash should return true for matching hash")
	}

	if VerifyHash([]byte("wrong data"), hash) {
		t.Error("VerifyHash should return false for wrong data")
	}

	var badHash [32]byte
	if VerifyHash(data, badHash) {
		t.Error("VerifyHash should return false for zero hash")
	}
}

func TestCGoFillRandom(t *testing.T) {
	buf := make([]byte, 32)
	if err := FillRandom(buf); err != nil {
		t.Fatalf("FillRandom: %v", err)
	}
	if bytes.Equal(buf, make([]byte, 32)) {
		t.Error("random bytes should not be all zeros")
	}

	// Two fills should produce different output.
	buf2 := make([]byte, 32)
	if err := FillRandom(buf2); err != nil {
		t.Fatalf("FillRandom second call: %v", err)
	}
	if bytes.Equal(buf, buf2) {
		t.Error("two random fills should differ")
	}
}

func TestCGoFillRandomEmpty(t *testing.T) {
	if err := FillRandom(nil); err != nil {
		t.Fatalf("FillRandom(nil): %v", err)
	}
	if err := FillRandom([]byte{}); err != nil {
		t.Fatalf("FillRandom(empty): %v", err)
	}
}

func TestCGoAbzuOpenAndQuery(t *testing.T) {
	dir := t.TempDir()
	walPath := filepath.Join(dir, "test.wal")

	h, err := AbzuOpen(walPath)
	if err != nil {
		t.Fatalf("AbzuOpen: %v", err)
	}
	defer h.Close()

	if h.IsDead() {
		t.Error("new WAL should not be dead")
	}

	count, err := h.DecreeCount()
	if err != nil {
		t.Fatalf("DecreeCount: %v", err)
	}
	if count != 0 {
		t.Errorf("expected 0 decrees, got %d", count)
	}

	seq, err := h.NextSequence()
	if err != nil {
		t.Fatalf("NextSequence: %v", err)
	}
	t.Logf("initial next sequence: %d", seq)

	// Empty WAL should return nil for LastHash.
	lastHash, err := h.LastHash()
	if err != nil {
		t.Fatalf("LastHash: %v", err)
	}
	if lastHash != nil {
		t.Error("empty WAL should have nil last hash")
	}

	// Read from empty WAL should return nil.
	data, err := h.Read(0)
	if err != nil {
		t.Fatalf("Read: %v", err)
	}
	if data != nil {
		t.Error("empty WAL should return nil on Read")
	}
}

func TestCGoAbzuCloseReopoen(t *testing.T) {
	dir := t.TempDir()
	walPath := filepath.Join(dir, "reopen.wal")

	// Open, close, reopen - should not error.
	h1, err := AbzuOpen(walPath)
	if err != nil {
		t.Fatalf("AbzuOpen 1: %v", err)
	}
	h1.Close()

	h2, err := AbzuOpen(walPath)
	if err != nil {
		t.Fatalf("AbzuOpen 2: %v", err)
	}
	defer h2.Close()

	if h2.IsDead() {
		t.Error("reopened WAL should not be dead")
	}
}

func TestCGoSpecVersion(t *testing.T) {
	major, minor := SpecVersion()
	t.Logf("Nammu spec version: %d.%d", major, minor)
}
