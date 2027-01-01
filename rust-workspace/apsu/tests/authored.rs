//! Recovery must never discard intact records or trust foreign ones.

use apsu::decree::{Decree, DecreeType, Operation};
use apsu::wal::Wal;
use nammu::sign::Keypair;

fn new_key() -> [u8; 32] {
    nammu::seal::generate_key().unwrap()
}

#[test]
fn wrong_key_is_an_error_and_keeps_data() {
    let dir = tempfile::tempdir().unwrap();
    let kp = Keypair::generate().unwrap();
    let (key, other_key) = (new_key(), new_key());
    let mut d = Decree {
        sequence: 0,
        timestamp_nanos: 1,
        decree_type: DecreeType::Standard,
        spec_major: 1,
        spec_minor: 0,
        operation: Some(Operation::Asaru),
        parent_hash: None,
        holder_key: kp.public_key(),
        payload: b"x".to_vec(),
        signature: [0; 64],
    };
    d.signature = kp.sign(&d.signable_bytes());
    Wal::open_encrypted(dir.path(), key).unwrap().append(&d).unwrap();
    let seg = dir.path().join("segment_000000.wal");
    let before = std::fs::read(&seg).unwrap();

    assert!(Wal::open_encrypted(dir.path(), other_key).is_err());
    assert!(Wal::open(dir.path()).is_err());
    assert_eq!(before, std::fs::read(&seg).unwrap());
    assert_eq!(Wal::open_encrypted(dir.path(), key).unwrap().next_sequence(), 1);
}

#[test]
fn authored_open_rejects_another_signer() {
    let dir = tempfile::tempdir().unwrap();
    let key = new_key();
    let (me, other) = (Keypair::generate().unwrap(), Keypair::generate().unwrap());
    let mut wal = Wal::open_authored(dir.path(), key, me.public_key()).unwrap();
    wal.commit(&me, b"mine".to_vec()).unwrap();
    drop(wal);
    let mut wal = Wal::open_encrypted(dir.path(), key).unwrap();
    wal.commit(&other, b"theirs".to_vec()).unwrap();
    drop(wal);

    assert!(Wal::open_authored(dir.path(), key, me.public_key()).is_err());
}
fn three_records(dir: &std::path::Path, kp: &Keypair, key: [u8; 32]) -> std::path::PathBuf {
    let mut wal = Wal::open_authored(dir, key, kp.public_key()).unwrap();
    for p in [b"a", b"b", b"c"] {
        wal.commit(kp, p.to_vec()).unwrap();
    }
    dir.join("segment_000000.wal")
}

#[test]
fn flipped_bit_is_an_error_and_keeps_data() {
    let dir = tempfile::tempdir().unwrap();
    let kp = Keypair::generate().unwrap();
    let key = new_key();
    let seg = three_records(dir.path(), &kp, key);
    let mut bytes = std::fs::read(&seg).unwrap();
    let mid = bytes.len() / 2;
    bytes[mid] ^= 1;
    std::fs::write(&seg, &bytes).unwrap();

    assert!(Wal::open_authored(dir.path(), key, kp.public_key()).is_err());
    assert_eq!(bytes, std::fs::read(&seg).unwrap());
}

#[test]
fn torn_tail_is_dropped_and_backed_up() {
    let dir = tempfile::tempdir().unwrap();
    let kp = Keypair::generate().unwrap();
    let key = new_key();
    let seg = three_records(dir.path(), &kp, key);
    let bytes = std::fs::read(&seg).unwrap();
    std::fs::write(&seg, &bytes[..bytes.len() - 7]).unwrap();

    let wal = Wal::open_authored(dir.path(), key, kp.public_key()).unwrap();
    assert_eq!(wal.next_sequence(), 2);
    assert_eq!(std::fs::read(seg.with_extension("wal.torn")).unwrap(), bytes[..bytes.len() - 7]);
}

#[test]
fn second_torn_tail_keeps_the_first_backup() {
    let dir = tempfile::tempdir().unwrap();
    let kp = Keypair::generate().unwrap();
    let key = new_key();
    let seg = three_records(dir.path(), &kp, key);
    let cut = |by: usize| {
        let bytes = std::fs::read(&seg).unwrap();
        std::fs::write(&seg, &bytes[..bytes.len() - by]).unwrap();
        bytes[..bytes.len() - by].to_vec()
    };
    let first = cut(7);
    drop(Wal::open_authored(dir.path(), key, kp.public_key()).unwrap());
    let second = cut(7);
    drop(Wal::open_authored(dir.path(), key, kp.public_key()).unwrap());

    assert_eq!(std::fs::read(seg.with_extension("wal.torn")).unwrap(), first);
    assert_eq!(std::fs::read(seg.with_extension("wal.torn.1")).unwrap(), second);
}

#[test]
fn empty_last_segment_does_not_block_open() {
    let dir = tempfile::tempdir().unwrap();
    let kp = Keypair::generate().unwrap();
    let key = new_key();
    three_records(dir.path(), &kp, key);
    std::fs::write(dir.path().join("segment_000001.wal"), b"").unwrap();

    let wal = Wal::open_authored(dir.path(), key, kp.public_key()).unwrap();
    assert_eq!(wal.next_sequence(), 3);
}
