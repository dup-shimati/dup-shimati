//! # FFI - C ABI Exports
//!
//! Exposes Nammu's cryptographic primitives as C-callable functions.
//! All functions are `extern "C"` with `#[no_mangle]`.
//!
//! ## Memory Ownership Rules
//!
//! - Caller allocates all buffers and passes (pointer, length) pairs
//! - Nammu fills buffers but never allocates heap memory across FFI
//! - Return value: 0 = success, negative = error code
//! - Opaque handles (keypair) are heap-allocated by Nammu and freed
//!   by explicit `_free` calls
//!
//! ## Error Codes
//!
//! | Code | Meaning               |
//! |------|-----------------------|
//! |  0   | Success               |
//! | -1   | Buffer too small      |
//! | -2   | Signature invalid     |
//! | -3   | Decryption failed     |
//! | -4   | KDF failed            |
//! | -5   | Invalid key           |
//! | -6   | Entropy failed        |
//! | -7   | Invalid parameter     |
//! | -8   | Null pointer          |
//! | -9   | Key error             |

use std::slice;
use crate::{entropy, hash, sign};
use crate::error::NammuError;

/// Convert NammuError to FFI error code.
fn error_to_code(e: &NammuError) -> i32 {
    match e {
        NammuError::BufferTooSmall { .. } => -1,
        NammuError::SignatureInvalid => -2,
        NammuError::DecryptionFailed => -3,
        NammuError::KdfFailed { .. } => -4,
        NammuError::InvalidKey { .. } => -5,
        NammuError::EntropyFailed => -6,
        NammuError::InvalidParameter { .. } => -7,
        NammuError::KeyError { .. } => -9,
    }
}

// --- Entropy ---

/// Fill a buffer with cryptographically secure random bytes.
///
/// # Safety
/// `buf` must point to `len` valid, writable bytes.
#[no_mangle]
pub unsafe extern "C" fn nammu_entropy_fill(buf: *mut u8, len: usize) -> i32 {
    if buf.is_null() {
        return -8;
    }
    let slice = unsafe { slice::from_raw_parts_mut(buf, len) };
    match entropy::fill_random(slice) {
        Ok(()) => 0,
        Err(ref e) => error_to_code(e),
    }
}

// --- Hashing ---

/// Compute BLAKE3 hash. Output is always 32 bytes.
///
/// # Safety
/// `data` must point to `data_len` readable bytes.
/// `out` must point to at least 32 writable bytes.
#[no_mangle]
pub unsafe extern "C" fn nammu_hash_blake3(
    data: *const u8,
    data_len: usize,
    out: *mut u8,
) -> i32 {
    if data.is_null() || out.is_null() {
        return -8;
    }
    let input = unsafe { slice::from_raw_parts(data, data_len) };
    let h = hash::hash(input);
    let out_slice = unsafe { slice::from_raw_parts_mut(out, 32) };
    out_slice.copy_from_slice(&h);
    0
}

/// Verify data against expected BLAKE3 hash. Returns 0 if match, -2 if not.
///
/// # Safety
/// `data` must point to `data_len` bytes. `expected` must point to 32 bytes.
#[no_mangle]
pub unsafe extern "C" fn nammu_hash_verify(
    data: *const u8,
    data_len: usize,
    expected: *const u8,
) -> i32 {
    if data.is_null() || expected.is_null() {
        return -8;
    }
    let input = unsafe { slice::from_raw_parts(data, data_len) };
    let exp = unsafe { slice::from_raw_parts(expected, 32) };
    let mut exp_arr = [0u8; 32];
    exp_arr.copy_from_slice(exp);
    if hash::verify(input, &exp_arr) { 0 } else { -2 }
}

// --- Signing ---

/// Opaque keypair handle for FFI.
pub struct NammuKeypair(sign::Keypair);

/// Generate a new Ed25519 keypair. Returns handle via `out`.
///
/// # Safety
/// `out` must point to a valid `*mut NammuKeypair` location.
#[no_mangle]
pub unsafe extern "C" fn nammu_keypair_generate(
    out: *mut *mut NammuKeypair,
) -> i32 {
    if out.is_null() {
        return -8;
    }
    match sign::Keypair::generate() {
        Ok(kp) => {
            let boxed = Box::new(NammuKeypair(kp));
            unsafe { *out = Box::into_raw(boxed) };
            0
        }
        Err(ref e) => error_to_code(e),
    }
}

/// Free a keypair handle (zeroizes key material).
///
/// # Safety
/// `handle` must be a valid pointer returned by `nammu_keypair_generate`.
#[no_mangle]
pub unsafe extern "C" fn nammu_keypair_free(handle: *mut NammuKeypair) {
    if !handle.is_null() {
        let _ = unsafe { Box::from_raw(handle) };
        // Drop runs, which triggers ZeroizeOnDrop on the inner Keypair
    }
}

/// Get the public key from a keypair handle. Output: 32 bytes.
///
/// # Safety
/// `handle` must be valid. `out` must point to 32 writable bytes.
#[no_mangle]
pub unsafe extern "C" fn nammu_keypair_public_key(
    handle: *const NammuKeypair,
    out: *mut u8,
) -> i32 {
    if handle.is_null() || out.is_null() {
        return -8;
    }
    let kp = unsafe { &(*handle).0 };
    let pk = kp.public_key();
    let out_slice = unsafe { slice::from_raw_parts_mut(out, 32) };
    out_slice.copy_from_slice(&pk);
    0
}

/// Sign a message with a keypair. Output: 64-byte signature.
///
/// # Safety
/// `handle` must be valid. `msg` must point to `msg_len` bytes.
/// `sig_out` must point to 64 writable bytes.
#[no_mangle]
pub unsafe extern "C" fn nammu_sign(
    handle: *const NammuKeypair,
    msg: *const u8,
    msg_len: usize,
    sig_out: *mut u8,
) -> i32 {
    if handle.is_null() || msg.is_null() || sig_out.is_null() {
        return -8;
    }
    let kp = unsafe { &(*handle).0 };
    let message = unsafe { slice::from_raw_parts(msg, msg_len) };
    let sig = kp.sign(message);
    let out_slice = unsafe { slice::from_raw_parts_mut(sig_out, 64) };
    out_slice.copy_from_slice(&sig);
    0
}

/// Verify an Ed25519 signature. Returns 0 if valid, -2 if invalid.
///
/// # Safety
/// `msg` -> `msg_len` bytes. `pub_key` -> 32 bytes. `sig` -> 64 bytes.
#[no_mangle]
pub unsafe extern "C" fn nammu_verify(
    msg: *const u8,
    msg_len: usize,
    pub_key: *const u8,
    sig: *const u8,
) -> i32 {
    if msg.is_null() || pub_key.is_null() || sig.is_null() {
        return -8;
    }
    let message = unsafe { slice::from_raw_parts(msg, msg_len) };
    let pk_slice = unsafe { slice::from_raw_parts(pub_key, 32) };
    let sig_slice = unsafe { slice::from_raw_parts(sig, 64) };

    let mut pk = [0u8; 32];
    let mut signature = [0u8; 64];
    pk.copy_from_slice(pk_slice);
    signature.copy_from_slice(sig_slice);

    match sign::verify(message, &pk, &signature) {
        Ok(()) => 0,
        Err(ref e) => error_to_code(e),
    }
}

// --- Spec Version ---

/// Returns the specification major version.
#[no_mangle]
pub extern "C" fn nammu_spec_major() -> u16 {
    crate::SPEC_MAJOR
}

/// Returns the specification minor version.
#[no_mangle]
pub extern "C" fn nammu_spec_minor() -> u16 {
    crate::SPEC_MINOR
}
