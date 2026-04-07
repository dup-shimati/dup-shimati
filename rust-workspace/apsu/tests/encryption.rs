//! Tests for WAL encryption at rest (G1 fix).

use apsu::decree::{Decree, DecreeType, Operation};
use apsu::wal::Wal;
use nammu::sign::Keypair;
use nammu::seal;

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
        payload: format!("encrypt-test-{}", seq).into_bytes(),
        signature: [0u8; 64],
    };
    let signable = d.signable_bytes();
    d.signature = kp.sign(&signable);
    d
}

#[test]
fn encrypted_write_read_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let key = seal::generate_key().unwrap();

    // Write encrypted
    let h0;
    let h1;
    {
        let mut wal = Wal::open_encrypted(dir.path(), key).unwrap();
        assert!(wal.is_encrypted());

        let d0 = make_decree(0, None);
        h0 = wal.append(&d0).unwrap();

        let d1 = make_decree(1, Some(h0));
        h1 = wal.append(&d1).unwrap();
    }

    // Read back with same key
    let wal = Wal::open_encrypted(dir.path(), key).unwrap();
    assert_eq!(wal.decree_count(), 2);

    let d0 = wal.read(0).unwrap().unwrap();
    assert_eq!(d0.sequence, 0);
    assert!(d0.verify_signature());

    let d1 = wal.read(1).unwrap().unwrap();
    assert_eq!(d1.sequence, 1);
    assert!(d1.verify_chain(&d0));
}

#[test]
fn encrypted_recovery_preserves_state() {
    let dir = tempfile::tempdir().unwrap();
    let key = seal::generate_key().unwrap();

    let expected_hash;
    {
        let mut wal = Wal::open_encrypted(dir.path(), key).unwrap();
        let mut parent = None;
        for i in 0..20 {
            let d = make_decree(i, parent);
            let h = wal.append(&d).unwrap();
            parent = Some(h);
        }
        expected_hash = parent;
    }

    // Reopen
    let wal = Wal::open_encrypted(dir.path(), key).unwrap();
    assert_eq!(wal.decree_count(), 20);
    assert_eq!(wal.last_hash().map(|h| *h), expected_hash);
}

#[test]
fn wrong_key_fails_cleanly() {
    let dir = tempfile::tempdir().unwrap();
    let key1 = seal::generate_key().unwrap();
    let key2 = seal::generate_key().unwrap();

    // Write with key1
    {
        let mut wal = Wal::open_encrypted(dir.path(), key1).unwrap();
        let d = make_decree(0, None);
        wal.append(&d).unwrap();
    }

    // Read with key2 - should recover 0 decrees (decryption fails,
    // falls back to plaintext, deserialization fails, stops)
    let wal = Wal::open_encrypted(dir.path(), key2).unwrap();
    assert_eq!(wal.decree_count(), 0, "wrong key should recover 0 decrees");
}

#[test]
fn unencrypted_wal_readable_without_key() {
    let dir = tempfile::tempdir().unwrap();

    // Write without encryption
    {
        let mut wal = Wal::open(dir.path()).unwrap();
        assert!(!wal.is_encrypted());
        let d = make_decree(0, None);
        wal.append(&d).unwrap();
    }

    // Read without encryption
    let wal = Wal::open(dir.path()).unwrap();
    assert_eq!(wal.decree_count(), 1);
    let d = wal.read(0).unwrap().unwrap();
    assert_eq!(d.sequence, 0);
}

#[test]
fn encrypted_data_not_plaintext_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let key = seal::generate_key().unwrap();

    let payload_text = "THIS_IS_SECRET_PAYLOAD_DATA";

    {
        let mut wal = Wal::open_encrypted(dir.path(), key).unwrap();
        let kp = Keypair::from_seed(&[1u8; 32]);
        let mut d = Decree {
            sequence: 0,
            timestamp_nanos: 1_700_000_000_000_000_000,
            decree_type: DecreeType::Standard,
            spec_major: 1,
            spec_minor: 0,
            operation: Some(Operation::Asaru),
            parent_hash: None,
            holder_key: kp.public_key(),
            payload: payload_text.as_bytes().to_vec(),
            signature: [0u8; 64],
        };
        let signable = d.signable_bytes();
        d.signature = kp.sign(&signable);
        wal.append(&d).unwrap();
    }

    // Read raw segment file - the payload text should NOT appear
    let segment = std::fs::read_dir(dir.path()).unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().ends_with(".wal"))
        .unwrap();
    let raw_bytes = std::fs::read(segment.path()).unwrap();
    let raw_str = String::from_utf8_lossy(&raw_bytes);

    assert!(
        !raw_str.contains(payload_text),
        "plaintext payload found in encrypted WAL file!"
    );
}

#[test]
fn encrypted_chain_integrity_holds() {
    let dir = tempfile::tempdir().unwrap();
    let key = seal::generate_key().unwrap();

    let mut wal = Wal::open_encrypted(dir.path(), key).unwrap();
    let mut parent = None;
    let mut decrees = Vec::new();

    for i in 0..10 {
        let d = make_decree(i, parent);
        let h = wal.append(&d).unwrap();
        decrees.push(d);
        parent = Some(h);
    }

    // Verify chain
    for i in 1..10 {
        let d = wal.read(i as u64).unwrap().unwrap();
        let prev = wal.read((i - 1) as u64).unwrap().unwrap();
        assert!(d.verify_chain(&prev), "chain break at seq {}", i);
        assert!(d.verify_signature(), "invalid sig at seq {}", i);
    }
}
