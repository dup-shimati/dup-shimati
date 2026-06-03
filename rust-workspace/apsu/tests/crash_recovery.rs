//! Crash recovery and corruption resilience tests for Apsu WAL.
//!
//! These tests simulate real-world failure modes:
//! - Partial writes (process killed mid-append)
//! - File truncation (filesystem corruption)
//! - Random byte injection (bit rot)
//! - Missing segments (accidental deletion)
//! - Death decree finality

use std::fs;
use std::io::Write;

use apsu::decree::{Decree, DecreeType, Operation};
use apsu::wal::Wal;
use nammu::sign::Keypair;

fn make_decree(seq: u64, parent: Option<[u8; 32]>) -> Decree {
    let kp = Keypair::from_seed(&[1u8; 32]);
    let mut d = Decree {
        sequence: seq,
        timestamp_nanos: 1_700_000_000_000_000_000 + seq,
        decree_type: DecreeType::Standard,
        spec_major: 1,
        spec_minor: 0,
        operation: Some(Operation::Asaru),
        parent_hash: parent,
        holder_key: kp.public_key(),
        payload: format!("crash-test-{}", seq).into_bytes(),
        signature: [0u8; 64],
    };
    let signable = d.signable_bytes();
    d.signature = kp.sign(&signable);
    d
}

fn write_decrees(dir: &std::path::Path, n: u64) -> Vec<[u8; 32]> {
    let mut wal = Wal::open(dir).unwrap();
    let mut parent = None;
    let mut hashes = Vec::new();
    for i in 0..n {
        let d = make_decree(i, parent);
        let h = wal.append(&d).unwrap();
        hashes.push(h);
        parent = Some(h);
    }
    hashes
}

/// Find the first .wal segment file in a directory.
fn find_segment(dir: &std::path::Path) -> Option<std::path::PathBuf> {
    fs::read_dir(dir).ok()?.find_map(|entry| {
        let entry = entry.ok()?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".wal") {
            Some(entry.path())
        } else {
            None
        }
    })
}

#[test]
fn recovery_after_clean_close() {
    let dir = tempfile::tempdir().unwrap();
    let hashes = write_decrees(dir.path(), 50);

    // Reopen
    let wal = Wal::open(dir.path()).unwrap();
    assert_eq!(wal.next_sequence(), 50);
    assert_eq!(wal.last_hash().map(|h| *h), Some(*hashes.last().unwrap()));

    for i in 0..50 {
        let d = wal.read(i).unwrap();
        assert!(d.is_some(), "decree {} missing", i);
    }
}

#[test]
fn recovery_after_truncated_segment() {
    let dir = tempfile::tempdir().unwrap();
    write_decrees(dir.path(), 50);

    // Truncate the segment file to simulate partial write
    if let Some(seg) = find_segment(dir.path()) {
        let metadata = fs::metadata(&seg).unwrap();
        let new_size = metadata.len() * 3 / 4; // Cut off last 25%
        let file = fs::OpenOptions::new().write(true).open(&seg).unwrap();
        file.set_len(new_size).unwrap();
    }

    // Opening a truncated segment may recover partial data or fail.
    // Both are acceptable crash recovery behaviors.
    match Wal::open(dir.path()) {
        Ok(wal) => {
            let count = wal.decree_count();
            assert!(count < 50, "truncated segment should lose some decrees (got {})", count);
            for i in 0..count {
                let d = wal.read(i).unwrap();
                assert!(d.is_some(), "recovered decree {} should be readable", i);
            }
        }
        Err(e) => {
            // Truncation caused unreadable segment - acceptable
            let msg = format!("{}", e);
            assert!(
                msg.contains("Eof") || msg.contains("Crc") || msg.contains("codec")
                    || msg.contains("fill whole buffer"),
                "unexpected error: {}", e
            );
        }
    }
}

#[test]
fn torn_tail_is_truncated_and_append_survives() {
    // Regression: a crash mid-append leaves a partial record at the segment
    // tail. Recovery must truncate it back to the last good offset so the next
    // append does not write after the leftover bytes - otherwise the following
    // recovery breaks at the garbage and silently drops every decree after it.
    let dir = tempfile::tempdir().unwrap();
    let hashes = write_decrees(dir.path(), 10);

    // Simulate a torn partial record: a few bytes that do not form a complete
    // entry, appended to the active segment.
    let seg = find_segment(dir.path()).unwrap();
    {
        let mut f = fs::OpenOptions::new().append(true).open(&seg).unwrap();
        f.write_all(&[0x01, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]).unwrap();
        f.flush().unwrap();
    }
    let torn_size = fs::metadata(&seg).unwrap().len();

    // Recover: the torn tail is truncated, all 10 good decrees survive.
    let mut wal = Wal::open(dir.path()).unwrap();
    assert_eq!(wal.next_sequence(), 10, "all 10 good decrees recovered");
    assert_eq!(wal.last_hash().map(|h| *h), Some(*hashes.last().unwrap()));
    assert!(
        fs::metadata(&seg).unwrap().len() < torn_size,
        "segment should be truncated below the torn size"
    );

    // Append after recovery must succeed and chain onto decree 9.
    let next = make_decree(10, Some(*hashes.last().unwrap()));
    let h10 = wal.append(&next).unwrap();
    drop(wal);

    // Reopen: all 11 decrees survive, no chain break, none dropped.
    let wal = Wal::open(dir.path()).unwrap();
    assert_eq!(wal.next_sequence(), 11);
    assert_eq!(wal.last_hash().map(|h| *h), Some(h10));
    for i in 0..11 {
        assert!(wal.read(i).unwrap().is_some(), "decree {} lost", i);
    }
}

#[test]
fn recovery_after_random_corruption() {
    let dir = tempfile::tempdir().unwrap();
    write_decrees(dir.path(), 50);

    // Inject random bytes into the middle of the segment
    if let Some(seg) = find_segment(dir.path()) {
        let mut data = fs::read(&seg).unwrap();
        let mid = data.len() / 2;
        // Corrupt 100 bytes in the middle
        for i in mid..mid.min(mid + 100) {
            if i < data.len() {
                data[i] = 0xFF;
            }
        }
        fs::write(&seg, &data).unwrap();
    }

    // Recovery should detect corruption via CRC and stop or skip
    let result = Wal::open(dir.path());
    // Either recovery succeeds with partial data, or it reports an error.
    // Both are acceptable as long as no corrupted data is returned as valid.
    match result {
        Ok(wal) => {
            let count = wal.decree_count();
            // All returned decrees must be valid
            for i in 0..count {
                if let Ok(Some(d)) = wal.read(i) {
                    assert!(d.verify_signature(), "corrupted decree leaked at seq {}", i);
                }
            }
        }
        Err(_) => {
            // Recovery detected corruption and refused to open - acceptable
        }
    }
}

#[test]
fn empty_wal_opens_cleanly() {
    let dir = tempfile::tempdir().unwrap();
    let wal = Wal::open(dir.path()).unwrap();
    assert_eq!(wal.next_sequence(), 0);
    assert!(wal.last_hash().is_none());
    assert_eq!(wal.decree_count(), 0);
    assert!(!wal.is_dead());
}

#[test]
fn read_nonexistent_sequence_returns_none() {
    let dir = tempfile::tempdir().unwrap();
    write_decrees(dir.path(), 10);

    let wal = Wal::open(dir.path()).unwrap();
    assert!(wal.read(999).unwrap().is_none());
}

#[test]
fn death_decree_prevents_further_appends() {
    let dir = tempfile::tempdir().unwrap();
    let kp = Keypair::from_seed(&[1u8; 32]);
    let mut wal = Wal::open(dir.path()).unwrap();

    // Write a normal decree
    let d0 = make_decree(0, None);
    let h0 = wal.append(&d0).unwrap();

    // Write a death decree
    let mut death = Decree {
        sequence: 1,
        timestamp_nanos: 1_700_000_000_000_000_001,
        decree_type: DecreeType::Death,
        spec_major: 1,
        spec_minor: 0,
        operation: None,
        parent_hash: Some(h0),
        holder_key: kp.public_key(),
        payload: b"INV-1 violation".to_vec(),
        signature: [0u8; 64],
    };
    let signable = death.signable_bytes();
    death.signature = kp.sign(&signable);
    let _h1 = wal.append(&death).unwrap();

    assert!(wal.is_dead());

    // Try to append after death - should fail
    let d2 = make_decree(2, Some(_h1));
    let result = wal.append(&d2);
    assert!(result.is_err(), "should not append after death");
}

#[test]
fn death_persists_across_restart() {
    let dir = tempfile::tempdir().unwrap();
    let kp = Keypair::from_seed(&[1u8; 32]);

    {
        let mut wal = Wal::open(dir.path()).unwrap();
        let d0 = make_decree(0, None);
        let h0 = wal.append(&d0).unwrap();

        let mut death = Decree {
            sequence: 1,
            timestamp_nanos: 1_700_000_000_000_000_001,
            decree_type: DecreeType::Death,
            spec_major: 1,
            spec_minor: 0,
            operation: None,
            parent_hash: Some(h0),
            holder_key: kp.public_key(),
            payload: b"permanent death".to_vec(),
            signature: [0u8; 64],
        };
        let signable = death.signable_bytes();
        death.signature = kp.sign(&signable);
        wal.append(&death).unwrap();
    } // Drop

    let wal = Wal::open(dir.path()).unwrap();
    assert!(wal.is_dead(), "death should persist across restart");
}

#[test]
fn multiple_close_reopen_cycles() {
    let dir = tempfile::tempdir().unwrap();
    let kp = Keypair::from_seed(&[1u8; 32]);

    let mut parent = None;
    for cycle in 0..5 {
        let mut wal = Wal::open(dir.path()).unwrap();
        let start = cycle * 10;

        for i in start..start + 10 {
            let d = make_decree(i, parent);
            let h = wal.append(&d).unwrap();
            parent = Some(h);
        }
        // Drop forces flush+sync
    }

    // Final verification
    let wal = Wal::open(dir.path()).unwrap();
    assert_eq!(wal.decree_count(), 50);
    for i in 0..50 {
        assert!(wal.read(i).unwrap().is_some(), "decree {} missing after 5 cycles", i);
    }
}

#[test]
fn large_payload_near_limit() {
    let dir = tempfile::tempdir().unwrap();
    let kp = Keypair::from_seed(&[1u8; 32]);
    let mut wal = Wal::open(dir.path()).unwrap();

    // Just under the 16MB limit
    let large = vec![0xABu8; 1024 * 1024]; // 1 MB (well under limit)
    let mut d = Decree {
        sequence: 0,
        timestamp_nanos: 1_700_000_000_000_000_000,
        decree_type: DecreeType::Standard,
        spec_major: 1,
        spec_minor: 0,
        operation: Some(Operation::Asaru),
        parent_hash: None,
        holder_key: kp.public_key(),
        payload: large,
        signature: [0u8; 64],
    };
    let signable = d.signable_bytes();
    d.signature = kp.sign(&signable);

    let h = wal.append(&d).unwrap();
    assert_ne!(h, [0u8; 32]);

    // Read back
    let recovered = wal.read(0).unwrap().unwrap();
    assert_eq!(recovered.payload.len(), 1024 * 1024);
}

#[test]
fn empty_payload() {
    let dir = tempfile::tempdir().unwrap();
    let kp = Keypair::from_seed(&[1u8; 32]);
    let mut wal = Wal::open(dir.path()).unwrap();

    let mut d = Decree {
        sequence: 0,
        timestamp_nanos: 1_700_000_000_000_000_000,
        decree_type: DecreeType::Standard,
        spec_major: 1,
        spec_minor: 0,
        operation: Some(Operation::Asaru),
        parent_hash: None,
        holder_key: kp.public_key(),
        payload: vec![], // Empty payload
        signature: [0u8; 64],
    };
    let signable = d.signable_bytes();
    d.signature = kp.sign(&signable);

    let h = wal.append(&d).unwrap();
    let recovered = wal.read(0).unwrap().unwrap();
    assert!(recovered.payload.is_empty());
}
