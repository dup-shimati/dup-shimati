//! A holder key and log written by an earlier release must keep opening.
//!
//! `fixtures/v1` was written with ed25519-dalek 2, chacha20poly1305 0.10 and
//! argon2 0.5. Never regenerate it: a failure here means users lose their data.

use apsu::ffi::*;
use std::ffi::CString;
use std::path::Path;

fn open(dir: &Path, pass: &[u8]) -> *mut ApsuHandle {
    let wal = CString::new(dir.join("wal").to_str().unwrap()).unwrap();
    let key = CString::new(dir.join("holder.key").to_str().unwrap()).unwrap();
    let mut handle = std::ptr::null_mut();
    let rc = unsafe { apsu_open_holder(wal.as_ptr(), key.as_ptr(), pass.as_ptr(), pass.len(), &mut handle) };
    assert_eq!(rc, 0, "apsu_open_holder");
    handle
}

fn commit(handle: *mut ApsuHandle, payload: &[u8]) {
    assert_eq!(unsafe { apsu_commit(handle, payload.as_ptr(), payload.len()) }, 0);
}

fn replay(handle: *mut ApsuHandle) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut buf = [0u8; 64];
    let mut len = 0;
    loop {
        match unsafe { apsu_replay_next(handle, buf.as_mut_ptr(), buf.len(), &mut len) } {
            0 => out.push(buf[..len].to_vec()),
            1 => return out,
            rc => panic!("apsu_replay_next: {rc}"),
        }
    }
}

#[test]
fn old_key_and_log_still_open_and_accept_writes() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/v1");
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("wal")).unwrap();
    for file in ["holder.key", "wal/segment_000000.wal"] {
        std::fs::copy(fixture.join(file), dir.path().join(file)).unwrap();
    }
    let pass = std::fs::read(fixture.join("passphrase")).unwrap();

    let handle = open(dir.path(), &pass);
    assert_eq!(replay(handle), [&b"first"[..], b"second", b"third"]);
    commit(handle, b"fourth");
    unsafe { apsu_close(handle) };

    let handle = open(dir.path(), &pass);
    assert_eq!(replay(handle), [&b"first"[..], b"second", b"third", b"fourth"]);
    unsafe { apsu_close(handle) };
}
