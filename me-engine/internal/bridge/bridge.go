package bridge

// Bridge to Nammu (Layer 0) via CGo.
//
// This file wraps the C ABI functions exported by the nammu Rust crate.
// All cryptographic operations in the Go layer flow through here.
//
// Build the Rust workspace first with cargo build --release. The linker
// flags below find it without environment variables.

/*
#cgo LDFLAGS: -L${SRCDIR}/../../../rust-workspace/target/release -Wl,-rpath,${SRCDIR}/../../../rust-workspace/target/release -lnammu -lapsu -lm -ldl -lpthread
#include <stdint.h>
#include <stdlib.h>

// Nammu FFI declarations (from nammu/src/ffi.rs)
extern int32_t nammu_entropy_fill(uint8_t* buf, size_t len);
extern int32_t nammu_hash_blake3(const uint8_t* data, size_t data_len, uint8_t* out);
extern int32_t nammu_hash_verify(const uint8_t* data, size_t data_len, const uint8_t* expected);
extern int32_t nammu_verify(const uint8_t* msg, size_t msg_len, const uint8_t* pub_key, const uint8_t* sig);
extern uint16_t nammu_spec_major();
extern uint16_t nammu_spec_minor();

// Apsu FFI declarations (from apsu/src/ffi.rs)
typedef struct ApsuHandle ApsuHandle;
extern int32_t apsu_open(const char* path, ApsuHandle** out);
extern int32_t apsu_open_encrypted(const char* path, const uint8_t* key, ApsuHandle** out);
extern void apsu_close(ApsuHandle* handle);
extern int32_t apsu_key_fingerprint(const char* key_path, uint8_t* out, size_t out_len);
extern int32_t apsu_open_holder_with(const char* path, const char* key_path, const uint8_t* pass, size_t pass_len, uint32_t memory_kib, uint32_t iterations, uint32_t lanes, ApsuHandle** out);
extern int32_t apsu_commit(ApsuHandle* handle, const uint8_t* payload, size_t len);
extern int32_t apsu_replay_next(ApsuHandle* handle, uint8_t* buf_out, size_t buf_len, size_t* bytes_written);
extern int32_t apsu_append(ApsuHandle* handle, const uint8_t* decree_bytes, size_t decree_len, uint8_t* hash_out);
extern int32_t apsu_read(const ApsuHandle* handle, uint64_t sequence, uint8_t* buf_out, size_t buf_len, size_t* bytes_written);
extern int32_t apsu_next_sequence(const ApsuHandle* handle, uint64_t* out);
extern int32_t apsu_last_hash(const ApsuHandle* handle, uint8_t* hash_out);
extern int32_t apsu_is_dead(const ApsuHandle* handle);
extern int32_t apsu_decree_count(const ApsuHandle* handle, uint64_t* out);
*/
import "C"

import (
	"errors"
	"fmt"
	"unsafe"
)

// --- Nammu Wrappers ---

// HashBLAKE3 computes the BLAKE3 hash of data. Returns 32 bytes.
func HashBLAKE3(data []byte) ([32]byte, error) {
	var out [32]byte
	var dataPtr *C.uint8_t
	if len(data) > 0 {
		dataPtr = (*C.uint8_t)(unsafe.Pointer(&data[0]))
	}
	rc := C.nammu_hash_blake3(dataPtr, C.size_t(len(data)), (*C.uint8_t)(unsafe.Pointer(&out[0])))
	if rc != 0 {
		return out, fmt.Errorf("nammu_hash_blake3 failed: %d", rc)
	}
	return out, nil
}

// VerifyHash checks if data matches the expected BLAKE3 hash.
func VerifyHash(data []byte, expected [32]byte) bool {
	var dataPtr *C.uint8_t
	if len(data) > 0 {
		dataPtr = (*C.uint8_t)(unsafe.Pointer(&data[0]))
	}
	rc := C.nammu_hash_verify(dataPtr, C.size_t(len(data)), (*C.uint8_t)(unsafe.Pointer(&expected[0])))
	return rc == 0
}

// VerifySignature checks an Ed25519 signature.
func VerifySignature(msg []byte, pubKey [32]byte, sig [64]byte) bool {
	var msgPtr *C.uint8_t
	if len(msg) > 0 {
		msgPtr = (*C.uint8_t)(unsafe.Pointer(&msg[0]))
	}
	rc := C.nammu_verify(
		msgPtr, C.size_t(len(msg)),
		(*C.uint8_t)(unsafe.Pointer(&pubKey[0])),
		(*C.uint8_t)(unsafe.Pointer(&sig[0])),
	)
	return rc == 0
}

// FillRandom fills buf with cryptographically secure random bytes.
func FillRandom(buf []byte) error {
	if len(buf) == 0 {
		return nil
	}
	rc := C.nammu_entropy_fill((*C.uint8_t)(unsafe.Pointer(&buf[0])), C.size_t(len(buf)))
	if rc != 0 {
		return fmt.Errorf("nammu_entropy_fill failed: %d", rc)
	}
	return nil
}

// SpecVersion returns the specification version from Nammu.
func SpecVersion() (major, minor uint16) {
	return uint16(C.nammu_spec_major()), uint16(C.nammu_spec_minor())
}

// --- Apsu Wrappers ---

// AbzuHandle wraps the opaque Apsu WAL handle.
type AbzuHandle struct {
	ptr *C.ApsuHandle
}

// AbzuOpen opens or creates a WAL at the given path.
func AbzuOpen(path string) (*AbzuHandle, error) {
	cPath := C.CString(path)
	defer C.free(unsafe.Pointer(cPath))

	var ptr *C.ApsuHandle
	rc := C.apsu_open(cPath, &ptr)
	if rc != 0 {
		return nil, fmt.Errorf("apsu_open failed: %d", rc)
	}
	return &AbzuHandle{ptr: ptr}, nil
}

// AbzuOpenEncrypted opens or creates an encrypted WAL.
// All payloads are sealed with XChaCha20-Poly1305 using the 32-byte key.
func AbzuOpenEncrypted(path string, key [32]byte) (*AbzuHandle, error) {
	cPath := C.CString(path)
	defer C.free(unsafe.Pointer(cPath))

	var ptr *C.ApsuHandle
	rc := C.apsu_open_encrypted(
		cPath,
		(*C.uint8_t)(unsafe.Pointer(&key[0])),
		&ptr,
	)
	if rc != 0 {
		return nil, fmt.Errorf("apsu_open_encrypted failed: %d", rc)
	}
	return &AbzuHandle{ptr: ptr}, nil
}

// KdfParams is the Argon2id cost of a holder key file.
type KdfParams struct {
	MemoryKiB, Iterations, Lanes uint32
}

// AbzuOpenHolder unlocks (or creates) the holder key and opens the encrypted
// WAL, verifying that this holder signed every decree in it. kdf applies only
// when the key is created; the zero value means the defaults.
func AbzuOpenHolder(walDir, keyFile string, passphrase []byte, kdf KdfParams) (*AbzuHandle, error) {
	if kdf == (KdfParams{}) {
		kdf = KdfParams{MemoryKiB: 131072, Iterations: 3, Lanes: 4}
	}
	if len(passphrase) == 0 {
		return nil, errors.New("empty passphrase")
	}
	cDir := C.CString(walDir)
	defer C.free(unsafe.Pointer(cDir))
	cKey := C.CString(keyFile)
	defer C.free(unsafe.Pointer(cKey))

	var ptr *C.ApsuHandle
	rc := C.apsu_open_holder_with(cDir, cKey,
		(*C.uint8_t)(unsafe.Pointer(&passphrase[0])), C.size_t(len(passphrase)),
		C.uint32_t(kdf.MemoryKiB), C.uint32_t(kdf.Iterations), C.uint32_t(kdf.Lanes), &ptr)
	if rc == -15 {
		return nil, errors.New("argon2 settings out of range: memory 65536 to 4194304 KiB, iterations 3 to 64, parallelism 1 to 64")
	}
	if rc == -14 {
		return nil, errors.New("wrong passphrase or missing holder key")
	}
	if rc != 0 {
		return nil, fmt.Errorf("apsu_open_holder failed: %d", rc)
	}
	return &AbzuHandle{ptr: ptr}, nil
}

// KeyFingerprint returns the short public key fingerprint of a holder key file.
func KeyFingerprint(keyFile string) (string, error) {
	cKey := C.CString(keyFile)
	defer C.free(unsafe.Pointer(cKey))

	var out [64]byte
	if rc := C.apsu_key_fingerprint(cKey, (*C.uint8_t)(unsafe.Pointer(&out[0])), C.size_t(len(out))); rc != 0 {
		return "", fmt.Errorf("read holder key %s: error %d", keyFile, rc)
	}
	return C.GoString((*C.char)(unsafe.Pointer(&out[0]))), nil
}

// Commit signs payload with the holder key and appends it as a decree.
func (h *AbzuHandle) Commit(payload []byte) error {
	if h.ptr == nil {
		return errors.New("abzu handle is closed")
	}
	if len(payload) == 0 {
		return errors.New("empty payload")
	}
	rc := C.apsu_commit(h.ptr, (*C.uint8_t)(unsafe.Pointer(&payload[0])), C.size_t(len(payload)))
	if rc != 0 {
		return fmt.Errorf("apsu_commit failed: %d", rc)
	}
	return nil
}

// Replay returns the payloads recovered by AbzuOpenHolder, oldest first.
// Each payload is returned once.
func (h *AbzuHandle) Replay() ([][]byte, error) {
	if h.ptr == nil {
		return nil, errors.New("abzu handle is closed")
	}
	var out [][]byte
	buf := make([]byte, 64*1024)
	for {
		var n C.size_t
		rc := C.apsu_replay_next(h.ptr, (*C.uint8_t)(unsafe.Pointer(&buf[0])), C.size_t(len(buf)), &n)
		switch rc {
		case 0:
			out = append(out, append([]byte(nil), buf[:n]...))
		case 1:
			return out, nil
		default:
			return nil, fmt.Errorf("apsu_replay_next failed: %d", rc)
		}
	}
}

// Close releases the WAL handle (flushes and syncs).
func (h *AbzuHandle) Close() {
	if h.ptr != nil {
		C.apsu_close(h.ptr)
		h.ptr = nil
	}
}

// Append writes a serialized decree to the WAL. Returns the BLAKE3 hash.
func (h *AbzuHandle) Append(decreeBytes []byte) ([32]byte, error) {
	var hashOut [32]byte
	if h.ptr == nil {
		return hashOut, errors.New("abzu handle is closed")
	}
	if len(decreeBytes) == 0 {
		// Guard before &decreeBytes[0]: indexing an empty slice panics.
		return hashOut, errors.New("empty decree")
	}
	rc := C.apsu_append(
		h.ptr,
		(*C.uint8_t)(unsafe.Pointer(&decreeBytes[0])),
		C.size_t(len(decreeBytes)),
		(*C.uint8_t)(unsafe.Pointer(&hashOut[0])),
	)
	if rc != 0 {
		return hashOut, fmt.Errorf("apsu_append failed: %d", rc)
	}
	return hashOut, nil
}

// Read retrieves a decree by sequence number. Returns nil if not found.
func (h *AbzuHandle) Read(sequence uint64) ([]byte, error) {
	if h.ptr == nil {
		return nil, errors.New("abzu handle is closed")
	}
	// Allocate a generous buffer (most decrees are < 4KB)
	bufSize := 64 * 1024 // 64KB
	buf := make([]byte, bufSize)
	var bytesWritten C.size_t

	rc := C.apsu_read(
		h.ptr,
		C.uint64_t(sequence),
		(*C.uint8_t)(unsafe.Pointer(&buf[0])),
		C.size_t(bufSize),
		&bytesWritten,
	)
	if rc != 0 {
		return nil, fmt.Errorf("apsu_read failed: %d", rc)
	}
	if bytesWritten == 0 {
		return nil, nil // Not found
	}
	return buf[:bytesWritten], nil
}

// NextSequence returns the next expected sequence number.
func (h *AbzuHandle) NextSequence() (uint64, error) {
	if h.ptr == nil {
		return 0, errors.New("abzu handle is closed")
	}
	var out C.uint64_t
	rc := C.apsu_next_sequence(h.ptr, &out)
	if rc != 0 {
		return 0, fmt.Errorf("apsu_next_sequence failed: %d", rc)
	}
	return uint64(out), nil
}

// LastHash returns the hash of the most recent decree.
// Returns nil if the WAL is empty.
func (h *AbzuHandle) LastHash() ([]byte, error) {
	if h.ptr == nil {
		return nil, errors.New("abzu handle is closed")
	}
	var hashOut [32]byte
	rc := C.apsu_last_hash(h.ptr, (*C.uint8_t)(unsafe.Pointer(&hashOut[0])))
	if rc == 1 {
		return nil, nil // Empty WAL
	}
	if rc != 0 {
		return nil, fmt.Errorf("apsu_last_hash failed: %d", rc)
	}
	return hashOut[:], nil
}

// IsDead returns whether the Tablet has entered the Death state.
func (h *AbzuHandle) IsDead() bool {
	if h.ptr == nil {
		return true
	}
	return C.apsu_is_dead(h.ptr) == 1
}

// DecreeCount returns the total number of decrees in the WAL.
func (h *AbzuHandle) DecreeCount() (uint64, error) {
	if h.ptr == nil {
		return 0, errors.New("abzu handle is closed")
	}
	var out C.uint64_t
	rc := C.apsu_decree_count(h.ptr, &out)
	if rc != 0 {
		return 0, fmt.Errorf("apsu_decree_count failed: %d", rc)
	}
	return uint64(out), nil
}
