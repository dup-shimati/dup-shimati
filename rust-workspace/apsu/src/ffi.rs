//! # Apsu FFI - C ABI for Go/Kotlin Consumption
//!
//! Exposes WAL operations through a C-compatible interface.
//! The Go ME engine calls these via CGo to persist decrees,
//! read state, create snapshots, and manage rollback.
//!
//! ## Handle Pattern
//!
//! The WAL is managed through an opaque handle (`ApsuHandle`).
//! Go code calls `apsu_open` to get a handle, uses it for all
//! operations, and calls `apsu_close` to release it.
//!
//! ## Thread Safety
//!
//! The WAL is NOT thread-safe internally. The Go ME engine must
//! ensure single-threaded access to the handle (which aligns with
//! the single-writer invariant - only one holder at a time).

use std::ffi::CStr;
use std::slice;

use crate::wal::Wal;
use crate::decree::Decree;
use crate::error::ApsuError;

/// Opaque WAL handle for FFI.
pub struct ApsuHandle {
    wal: Wal,
    /// Signing key, present only for handles from `apsu_open_holder`.
    holder: Option<nammu::sign::Keypair>,
    /// Exclusive lock on the WAL directory, released when the handle drops.
    _lock: Option<std::fs::File>,
}

/// Convert ApsuError to FFI error code.
fn error_to_code(e: &ApsuError) -> i32 {
    match e {
        ApsuError::Io(_) => -1,
        ApsuError::CrcMismatch { .. } => -2,
        ApsuError::ChainBreak { .. } => -3,
        ApsuError::RollbackBarrier { .. } => -4,
        ApsuError::SequenceViolation { .. } => -5,
        ApsuError::Unauthorized { .. } => -6,
        ApsuError::InvalidSegment { .. } => -7,
        ApsuError::CodecError { .. } => -8,
        ApsuError::TabletDead => -9,
        ApsuError::CryptoError { .. } => -10,
        ApsuError::HashMismatch { .. } => -13,
    }
}

/// Open or create a WAL at the given path.
///
/// # Safety
/// `path` must be a valid null-terminated UTF-8 C string.
/// `out` must point to a valid `*mut ApsuHandle` location.
#[no_mangle]
pub unsafe extern "C" fn apsu_open(
    path: *const std::os::raw::c_char,
    out: *mut *mut ApsuHandle,
) -> i32 {
    if path.is_null() || out.is_null() {
        return -11; // null pointer
    }

    let path_str = match unsafe { CStr::from_ptr(path) }.to_str() {
        Ok(s) => s,
        Err(_) => return -12, // invalid UTF-8
    };

    match Wal::open(path_str) {
        Ok(wal) => {
            let handle = Box::new(ApsuHandle { wal, holder: None, _lock: None });
            unsafe { *out = Box::into_raw(handle) };
            0
        }
        Err(ref e) => error_to_code(e),
    }
}

/// Open or create an ENCRYPTED WAL at the given path.
///
/// All decree payloads are sealed with XChaCha20-Poly1305.
///
/// # Safety
/// `path` must be a valid null-terminated UTF-8 C string.
/// `key` must point to exactly 32 readable bytes.
/// `out` must point to a valid `*mut ApsuHandle` location.
#[no_mangle]
pub unsafe extern "C" fn apsu_open_encrypted(
    path: *const std::os::raw::c_char,
    key: *const u8,
    out: *mut *mut ApsuHandle,
) -> i32 {
    if path.is_null() || key.is_null() || out.is_null() {
        return -11;
    }

    let path_str = match unsafe { CStr::from_ptr(path) }.to_str() {
        Ok(s) => s,
        Err(_) => return -12,
    };

    let key_slice = unsafe { slice::from_raw_parts(key, 32) };
    // Hold the key copy in a Zeroizing buffer so it is wiped on every return
    // path (including the error path), with a volatile write the optimizer
    // cannot elide.
    let mut key_arr = zeroize::Zeroizing::new([0u8; 32]);
    key_arr.copy_from_slice(key_slice);

    match Wal::open_encrypted(path_str, *key_arr) {
        Ok(wal) => {
            let handle = Box::new(ApsuHandle { wal, holder: None, _lock: None });
            unsafe { *out = Box::into_raw(handle) };
            0
        }
        Err(ref e) => error_to_code(e),
    }
}

/// Close a WAL handle (flushes, syncs, and frees memory).
///
/// # Safety
/// `handle` must be a valid pointer from `apsu_open`.
#[no_mangle]
pub unsafe extern "C" fn apsu_close(handle: *mut ApsuHandle) {
    if !handle.is_null() {
        let _ = unsafe { Box::from_raw(handle) };
        // Drop runs Wal::drop which flushes + syncs
    }
}

/// Append a decree to the WAL.
///
/// The decree is passed as serialized bytes (MessagePack).
/// Returns: 0 on success, negative on error.
/// On success, the decree's BLAKE3 hash is written to `hash_out` (32 bytes).
///
/// # Safety
/// `handle` must be valid. `decree_bytes` -> `decree_len` readable bytes.
/// `hash_out` must point to 32 writable bytes.
#[no_mangle]
pub unsafe extern "C" fn apsu_append(
    handle: *mut ApsuHandle,
    decree_bytes: *const u8,
    decree_len: usize,
    hash_out: *mut u8,
) -> i32 {
    if handle.is_null() || decree_bytes.is_null() || hash_out.is_null() {
        return -11;
    }

    let h = unsafe { &mut *handle };
    let bytes = unsafe { slice::from_raw_parts(decree_bytes, decree_len) };

    // Deserialize the decree
    let decree: Decree = match rmp_serde::from_slice(bytes) {
        Ok(d) => d,
        Err(_) => return -8, // codec error
    };

    match h.wal.append(&decree) {
        Ok(hash) => {
            let out = unsafe { slice::from_raw_parts_mut(hash_out, 32) };
            out.copy_from_slice(&hash);
            0
        }
        Err(ref e) => error_to_code(e),
    }
}

/// Read a decree by sequence number.
///
/// Returns: positive number = bytes written to `buf_out`.
/// 0 = decree not found. Negative = error.
///
/// # Safety
/// `handle` must be valid. `buf_out` -> `buf_len` writable bytes.
/// `bytes_written` must point to a valid usize location.
#[no_mangle]
pub unsafe extern "C" fn apsu_read(
    handle: *const ApsuHandle,
    sequence: u64,
    buf_out: *mut u8,
    buf_len: usize,
    bytes_written: *mut usize,
) -> i32 {
    if handle.is_null() || buf_out.is_null() || bytes_written.is_null() {
        return -11;
    }

    let h = unsafe { &*handle };

    match h.wal.read(sequence) {
        Ok(Some(decree)) => {
            match rmp_serde::to_vec(&decree) {
                Ok(serialized) => {
                    if serialized.len() > buf_len {
                        return -13; // buffer too small
                    }
                    let out = unsafe { slice::from_raw_parts_mut(buf_out, serialized.len()) };
                    out.copy_from_slice(&serialized);
                    unsafe { *bytes_written = serialized.len() };
                    0
                }
                Err(_) => -8,
            }
        }
        Ok(None) => {
            unsafe { *bytes_written = 0 };
            0
        }
        Err(ref e) => error_to_code(e),
    }
}

/// Get the next expected sequence number.
///
/// # Safety
/// `handle` must be valid. `out` must point to a valid u64.
#[no_mangle]
pub unsafe extern "C" fn apsu_next_sequence(
    handle: *const ApsuHandle,
    out: *mut u64,
) -> i32 {
    if handle.is_null() || out.is_null() {
        return -11;
    }
    let h = unsafe { &*handle };
    unsafe { *out = h.wal.next_sequence() };
    0
}

/// Get the hash of the most recent decree.
///
/// Returns: 0 if hash was written, 1 if WAL is empty (no hash).
///
/// # Safety
/// `handle` must be valid. `hash_out` must point to 32 writable bytes.
#[no_mangle]
pub unsafe extern "C" fn apsu_last_hash(
    handle: *const ApsuHandle,
    hash_out: *mut u8,
) -> i32 {
    if handle.is_null() || hash_out.is_null() {
        return -11;
    }
    let h = unsafe { &*handle };
    match h.wal.last_hash() {
        Some(hash) => {
            let out = unsafe { slice::from_raw_parts_mut(hash_out, 32) };
            out.copy_from_slice(hash);
            0
        }
        None => 1, // empty WAL
    }
}

/// Check if the Tablet is dead.
///
/// Returns: 0 = alive, 1 = dead.
///
/// # Safety
/// `handle` must be valid.
#[no_mangle]
pub unsafe extern "C" fn apsu_is_dead(handle: *const ApsuHandle) -> i32 {
    if handle.is_null() {
        return -11;
    }
    let h = unsafe { &*handle };
    if h.wal.is_dead() { 1 } else { 0 }
}

/// Get the total decree count.
///
/// # Safety
/// `handle` must be valid. `out` must point to a valid u64.
#[no_mangle]
pub unsafe extern "C" fn apsu_decree_count(
    handle: *const ApsuHandle,
    out: *mut u64,
) -> i32 {
    if handle.is_null() || out.is_null() {
        return -11;
    }
    let h = unsafe { &*handle };
    unsafe { *out = h.wal.decree_count() };
    0
}

/// Unlock (or create on an empty WAL) the holder key, then open the encrypted
/// WAL and verify that this holder signed every decree in it.
///
/// Returns 0 on success, -14 if the key cannot be created or unlocked.
///
/// # Safety
/// `path` and `key_path` must be valid C strings, `pass` -> `pass_len`
/// readable bytes, `out` a valid `*mut ApsuHandle` location.
#[no_mangle]
pub unsafe extern "C" fn apsu_open_holder(
    path: *const std::os::raw::c_char,
    key_path: *const std::os::raw::c_char,
    pass: *const u8,
    pass_len: usize,
    out: *mut *mut ApsuHandle,
) -> i32 {
    let cost = nammu::kdf::KdfParams::default();
    unsafe {
        apsu_open_holder_with(path, key_path, pass, pass_len, cost.memory_kib, cost.iterations, cost.lanes, out)
    }
}

/// `apsu_open_holder` with the Argon2 cost for a key that does not exist yet.
/// An existing key file keeps the settings it was created with.
///
/// Returns -15 when a new key is needed and the settings are out of range.
///
/// # Safety
/// As for `apsu_open_holder`.
#[no_mangle]
pub unsafe extern "C" fn apsu_open_holder_with(
    path: *const std::os::raw::c_char,
    key_path: *const std::os::raw::c_char,
    pass: *const u8,
    pass_len: usize,
    memory_kib: u32,
    iterations: u32,
    lanes: u32,
    out: *mut *mut ApsuHandle,
) -> i32 {
    if path.is_null() || key_path.is_null() || pass.is_null() || out.is_null() {
        return -11;
    }
    let (Ok(path), Ok(key_path)) = (
        unsafe { CStr::from_ptr(path) }.to_str(),
        unsafe { CStr::from_ptr(key_path) }.to_str(),
    ) else {
        return -12;
    };
    let pass = unsafe { slice::from_raw_parts(pass, pass_len) };

    let cost = nammu::kdf::KdfParams { memory_kib, iterations, lanes };
    match open_holder(path.as_ref(), key_path.as_ref(), pass, cost) {
        Ok(handle) => {
            unsafe { *out = Box::into_raw(Box::new(handle)) };
            0
        }
        Err(code) => code,
    }
}

fn open_holder(
    path: &std::path::Path,
    key_path: &std::path::Path,
    pass: &[u8],
    cost: nammu::kdf::KdfParams,
) -> Result<ApsuHandle, i32> {
    use nammu::holder;
    const KEY_ERROR: i32 = -14;

    if pass.is_empty() {
        return Err(KEY_ERROR);
    }
    // Taken before key creation, so two first runs cannot both make a key.
    let lock = lock_dir(path).map_err(|_| -1)?;
    if !key_path.exists() {
        // A new key cannot read an existing WAL, so never create one for it.
        if path.join("segment_000000.wal").exists() {
            return Err(KEY_ERROR);
        }
        cost.check().map_err(|_| -15)?;
        holder::key_generate_with(pass, key_path, cost).map_err(|_| KEY_ERROR)?;
    }
    // Keypair and salt must come from the same read of the key file.
    let store = std::fs::read(key_path).map_err(|_| KEY_ERROR)?;
    let store: nammu::kdf::EncryptedKeyStore =
        rmp_serde::from_slice(&store).map_err(|_| KEY_ERROR)?;
    let keypair = store.unlock(pass).map_err(|_| KEY_ERROR)?;
    let seal_key = zeroize::Zeroizing::new(
        holder::derive_seal_key_with(pass, &store.salt, store.params()).map_err(|_| KEY_ERROR)?,
    );
    let wal = Wal::open_authored(path, *seal_key, keypair.public_key())
        .map_err(|e| error_to_code(&e))?;
    Ok(ApsuHandle { wal, holder: Some(keypair), _lock: Some(lock) })
}

fn lock_dir(dir: &std::path::Path) -> std::io::Result<std::fs::File> {
    std::fs::create_dir_all(dir)?;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("LOCK"))?;
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        // SAFETY: the descriptor is open for the duration of the call.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(file)
}

/// Write the fingerprint of the key in `key_path` to `out` as a C string.
/// No passphrase is needed. Returns -14 when there is no readable key, -13
/// when `out` is too small.
///
/// # Safety
/// `key_path` must be a valid C string, `out` -> `out_len` writable bytes.
#[no_mangle]
pub unsafe extern "C" fn apsu_key_fingerprint(
    key_path: *const std::os::raw::c_char,
    out: *mut u8,
    out_len: usize,
) -> i32 {
    if key_path.is_null() || out.is_null() {
        return -11;
    }
    let Ok(key_path) = (unsafe { CStr::from_ptr(key_path) }).to_str() else {
        return -12;
    };
    let Ok(info) = nammu::holder::key_show(key_path.as_ref()) else {
        return -14;
    };
    let text = info.fingerprint.as_bytes();
    if text.len() >= out_len {
        return -13;
    }
    let out = unsafe { slice::from_raw_parts_mut(out, out_len) };
    out[..text.len()].copy_from_slice(text);
    out[text.len()] = 0;
    0
}

/// Sign `payload` with the holder key and append it as an ASARU decree.
///
/// # Safety
/// `handle` must be valid, `payload` -> `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn apsu_commit(
    handle: *mut ApsuHandle,
    payload: *const u8,
    len: usize,
) -> i32 {
    if handle.is_null() || payload.is_null() {
        return -11;
    }
    let h = unsafe { &mut *handle };
    let Some(ref holder) = h.holder else {
        return -6;
    };
    let payload = unsafe { slice::from_raw_parts(payload, len) }.to_vec();
    match h.wal.commit(holder, payload) {
        Ok(_) => 0,
        Err(ref e) => error_to_code(e),
    }
}

/// Pop the next replayed payload, oldest first.
///
/// Returns 0 with the payload in `buf_out`, 1 when none are left, or
/// -13 if the buffer is too small.
///
/// # Safety
/// `handle` must be valid, `buf_out` -> `buf_len` writable bytes,
/// `bytes_written` a valid usize location.
#[no_mangle]
pub unsafe extern "C" fn apsu_replay_next(
    handle: *mut ApsuHandle,
    buf_out: *mut u8,
    buf_len: usize,
    bytes_written: *mut usize,
) -> i32 {
    if handle.is_null() || buf_out.is_null() || bytes_written.is_null() {
        return -11;
    }
    let h = unsafe { &mut *handle };
    let Some(next) = h.wal.replay.front() else {
        return 1;
    };
    if next.len() > buf_len {
        return -13;
    }
    unsafe {
        slice::from_raw_parts_mut(buf_out, next.len()).copy_from_slice(next);
        *bytes_written = next.len();
    }
    h.wal.replay.pop_front();
    0
}
