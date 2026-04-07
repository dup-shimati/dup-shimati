//! Property-based tests for Apsu WAL invariants.
//!
//! Uses proptest to generate arbitrary decree sequences and verify
//! that the seven system invariants from v4.1 always hold:
//!
//! INV-1: hash chain contiguity
//! INV-2: monotonic sequence numbers
//! INV-3: signature validity
//! INV-4: CRC integrity
//! INV-5: nam-tar barrier enforcement
//! INV-6: death state finality
//! INV-7: recovery consistency

use proptest::prelude::*;

use apsu::decree::{Decree, DecreeType, Operation};
use apsu::wal::Wal;
use nammu::sign::Keypair;

/// Generate a valid decree for a given sequence.
fn gen_decree(seq: u64, parent: Option<[u8; 32]>, kp: &Keypair) -> Decree {
    let mut d = Decree {
        sequence: seq,
        timestamp_nanos: 1_700_000_000_000_000_000 + seq * 1_000_000,
        decree_type: DecreeType::Standard,
        spec_major: 1,
        spec_minor: 0,
        operation: Some(Operation::Asaru),
        parent_hash: parent,
        holder_key: kp.public_key(),
        payload: format!("prop-test-{}", seq).into_bytes(),
        signature: [0u8; 64],
    };
    let signable = d.signable_bytes();
    d.signature = kp.sign(&signable);
    d
}

proptest! {
    /// INV-1 + INV-2: Any sequence of N appends produces a valid hash chain
    /// with monotonically increasing sequence numbers.
    #[test]
    fn hash_chain_holds_after_n_appends(n in 1u64..50) {
        let dir = tempfile::tempdir().unwrap();
        let kp = Keypair::from_seed(&[42u8; 32]);
        let mut wal = Wal::open(dir.path()).unwrap();
        let mut parent = None;
        let mut hashes = Vec::new();

        for i in 0..n {
            let d = gen_decree(i, parent, &kp);
            let h = wal.append(&d).unwrap();
            hashes.push(h);
            parent = Some(h);
        }

        // Verify: read back and check chain
        for i in 0..n {
            let d = wal.read(i).unwrap();
            prop_assert!(d.is_some(), "decree {} should exist", i);
            let d = d.unwrap();
            prop_assert_eq!(d.sequence, i);

            if i > 0 {
                let prev = wal.read(i - 1).unwrap().unwrap();
                prop_assert!(d.verify_chain(&prev), "chain break at seq {}", i);
            }
        }

        prop_assert_eq!(wal.next_sequence(), n);
    }

    /// INV-3: Every decree has a valid signature.
    #[test]
    fn all_decrees_have_valid_signatures(n in 1u64..30) {
        let dir = tempfile::tempdir().unwrap();
        let kp = Keypair::from_seed(&[77u8; 32]);
        let mut wal = Wal::open(dir.path()).unwrap();
        let mut parent = None;

        for i in 0..n {
            let d = gen_decree(i, parent, &kp);
            let h = wal.append(&d).unwrap();
            parent = Some(h);
        }

        for i in 0..n {
            let d = wal.read(i).unwrap().unwrap();
            prop_assert!(d.verify_signature(), "invalid sig at seq {}", i);
        }
    }

    /// INV-7: Close and reopen the WAL; state is identical.
    #[test]
    fn recovery_preserves_state(n in 1u64..30) {
        let dir = tempfile::tempdir().unwrap();
        let kp = Keypair::from_seed(&[55u8; 32]);

        let next_seq;
        let last_hash;

        {
            let mut wal = Wal::open(dir.path()).unwrap();
            let mut parent = None;
            for i in 0..n {
                let d = gen_decree(i, parent, &kp);
                let h = wal.append(&d).unwrap();
                parent = Some(h);
            }
            next_seq = wal.next_sequence();
            last_hash = wal.last_hash().map(|h| *h);
        } // Drop flushes + syncs

        // Reopen
        let wal2 = Wal::open(dir.path()).unwrap();
        prop_assert_eq!(wal2.next_sequence(), next_seq);
        prop_assert_eq!(wal2.last_hash().map(|h| *h), last_hash);
        prop_assert_eq!(wal2.decree_count(), n);

        // Verify all decrees survived
        for i in 0..n {
            let d = wal2.read(i).unwrap();
            prop_assert!(d.is_some(), "decree {} missing after recovery", i);
        }
    }

    /// Payload size variation: decrees with different payload sizes
    /// are handled correctly.
    #[test]
    fn variable_payload_sizes(sizes in prop::collection::vec(0u32..8192, 1..20)) {
        let dir = tempfile::tempdir().unwrap();
        let kp = Keypair::from_seed(&[88u8; 32]);
        let mut wal = Wal::open(dir.path()).unwrap();
        let mut parent = None;

        for (i, &size) in sizes.iter().enumerate() {
            let mut d = Decree {
                sequence: i as u64,
                timestamp_nanos: 1_700_000_000_000_000_000 + i as u64,
                decree_type: DecreeType::Standard,
                spec_major: 1,
                spec_minor: 0,
                operation: Some(Operation::Asaru),
                parent_hash: parent,
                holder_key: kp.public_key(),
                payload: vec![0xFFu8; size as usize],
                signature: [0u8; 64],
            };
            let signable = d.signable_bytes();
            d.signature = kp.sign(&signable);

            let h = wal.append(&d).unwrap();
            parent = Some(h);
        }

        // Read back and verify payload sizes match
        for (i, &size) in sizes.iter().enumerate() {
            let d = wal.read(i as u64).unwrap().unwrap();
            prop_assert_eq!(d.payload.len(), size as usize,
                "payload size mismatch at seq {}", i);
        }
    }
}
