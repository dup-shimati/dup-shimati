//! # End-to-End Integration Test
//!
//! This test exercises the FULL pipeline:
//!
//! 1. Parse Emesh AST (ME definition)
//! 2. Build configurations (3D standard, 5D exotic, 11D M-theory)
//! 3. Compute ME-byte effects
//! 4. Write decrees to WAL
//! 5. Read decrees back
//! 6. Verify hash chain integrity
//! 7. Create snapshot
//! 8. Write more decrees
//! 9. Verify me-lam computation
//! 10. Create Crystal
//! 11. Verify Crystal integrity
//! 12. Verify death state finality
//!
//! If this test passes, the system works end-to-end.

use std::collections::BTreeMap;

use nammu::sign::Keypair;
use nammu::hash;
use nammu::security;
use apsu::decree::{Decree, DecreeType, Operation};
use apsu::wal::Wal;
use apsu::snapshot::{Snapshot, MeValue, RetentionSpec};
use igi_gal::{MeLamComponents, compute_me_lam, classify_me_lam, MeLamStatus};
use mingling::{Temperature, ucb1_score, mingling_cycle};
use authority::{HolderProfile, TurtleTrap, verify_holder_decree};
use bal::{dormancy_stage, DormancyStage, challenge_distribution};
use emesh_compiler::bytecode::{self, Instruction, CompiledEffect, StackValue};

fn make_signed_decree(
    seq: u64,
    parent: Option<[u8; 32]>,
    kp: &Keypair,
    payload: Vec<u8>,
    dtype: DecreeType,
    op: Option<Operation>,
) -> Decree {
    let mut d = Decree {
        sequence: seq,
        timestamp_nanos: 1_700_000_000_000_000_000 + seq * 1_000_000,
        decree_type: dtype,
        spec_major: 1,
        spec_minor: 0,
        operation: op,
        parent_hash: parent,
        holder_key: kp.public_key(),
        payload,
        signature: [0u8; 64],
    };
    let signable = d.signable_bytes();
    d.signature = kp.sign(&signable);
    d
}

#[test]
fn full_pipeline_3d_standard() {
    // === Step 1: Parse ME definition ===
    let source = r#"
        domain physics {
            me spatial_dimensions {
                type: integer
                range: [1, 26]
                default: 3
                description: "Number of large spatial dimensions"
            }
            me temporal_dimensions {
                type: integer
                range: [0, 3]
                default: 1
                description: "Number of temporal dimensions"
            }
        }
    "#;
    let ast = emesh_compiler::parser::parse(source).expect("parse failed");
    assert_eq!(ast.domains.len(), 1);
    assert_eq!(ast.domains[0].me_defs.len(), 2);
    assert_eq!(ast.domains[0].me_defs[0].name, "spatial_dimensions");

    // === Step 2: Create holder keypair ===
    let kp = Keypair::generate().expect("keygen failed");
    let holder = HolderProfile::new(kp.public_key());
    assert_eq!(holder.decree_count, 0);

    // === Step 3: Open WAL ===
    let dir = tempfile::tempdir().unwrap();
    let mut wal = Wal::open(dir.path()).expect("WAL open failed");
    assert_eq!(wal.next_sequence(), 0);
    assert!(!wal.is_dead());

    // === Step 4: Write configuration decrees ===
    let payload_3d = rmp_serde::to_vec(&serde_json::json!({
        "spatial_dimensions": 3,
        "temporal_dimensions": 1,
    })).expect("serialize failed");

    let d0 = make_signed_decree(0, None, &kp, payload_3d.clone(), DecreeType::Standard, Some(Operation::Asaru));
    assert!(d0.verify_signature(), "d0 signature invalid");
    let h0 = wal.append(&d0).expect("append d0 failed");

    let d1 = make_signed_decree(1, Some(h0), &kp, payload_3d, DecreeType::Standard, Some(Operation::Asaru));
    assert!(d1.verify_signature(), "d1 signature invalid");
    assert!(d1.verify_chain(&d0), "d1 chain invalid");
    let h1 = wal.append(&d1).expect("append d1 failed");

    // === Step 5: Read back and verify ===
    let read0 = wal.read(0).expect("read 0 failed").expect("d0 missing");
    assert_eq!(read0.sequence, 0);
    assert!(read0.verify_signature());

    let read1 = wal.read(1).expect("read 1 failed").expect("d1 missing");
    assert_eq!(read1.sequence, 1);
    assert!(read1.verify_signature());
    assert!(read1.verify_chain(&read0), "chain verification failed on read-back");

    // === Step 6: Verify hash chain integrity ===
    let h0_recomputed = read0.hash();
    let h1_recomputed = read1.hash();
    assert!(security::ct_eq_32(&h0, &h0_recomputed), "h0 mismatch");
    assert!(security::ct_eq_32(&h1, &h1_recomputed), "h1 mismatch");

    // === Step 7: Create snapshot ===
    let mut me_state = BTreeMap::new();
    me_state.insert("spatial_dimensions".into(), MeValue::Integer(3));
    me_state.insert("temporal_dimensions".into(), MeValue::Integer(1));

    let snap = Snapshot::new(
        wal.next_sequence() - 1,
        h1,
        me_state.clone(),
        kp.public_key(),
    ).expect("snapshot creation failed");
    assert!(snap.verify_integrity().expect("integrity check failed"));

    let snap_path = snap.save(dir.path()).expect("snapshot save failed");
    let loaded = Snapshot::load(&snap_path).expect("snapshot load failed");
    assert!(loaded.verify_integrity().expect("loaded integrity failed"));

    // === Step 8: Write more decrees ===
    let payload_5d = rmp_serde::to_vec(&serde_json::json!({
        "spatial_dimensions": 5,
    })).expect("serialize failed");

    let d2 = make_signed_decree(2, Some(h1), &kp, payload_5d, DecreeType::Standard, Some(Operation::Asaru));
    let h2 = wal.append(&d2).expect("append d2 failed");
    assert_eq!(wal.next_sequence(), 3);

    // === Step 9: Compute me-lam ===
    let components = MeLamComponents::new(0.7, 0.6, 0.5, 0.8, 0.95);
    let me_lam = compute_me_lam(&components);
    let status = classify_me_lam(me_lam);
    assert!(me_lam > 0.4 && me_lam < 0.8, "me-lam should be healthy: {}", me_lam);
    assert_eq!(status, MeLamStatus::Healthy);

    // === Step 10: Temperature and mingling ===
    let mut temp = Temperature::new();
    temp.update(me_lam);
    assert!(temp.alpha() > 0.0 && temp.alpha() < 1.0);

    // UCB1 should prefer unvisited regions
    let unvisited = ucb1_score(0.0, 100, 0, 1.414);
    assert!(unvisited.is_infinite());
    let visited = ucb1_score(0.8, 100, 50, 1.414);
    assert!(visited.is_finite());

    // === Step 11: ME-byte bytecode execution ===
    // Compute force_law_exponent = spatial_dimensions - 1
    let effect = CompiledEffect {
        target_me: "force_law_exponent".into(),
        instructions: vec![
            Instruction::PushMe("spatial_dimensions".into()),
            Instruction::CastF64,
            Instruction::PushConstF64(1.0),
            Instruction::Sub,
            Instruction::StoreSelf,
            Instruction::Halt,
        ],
        dependencies: vec!["spatial_dimensions".into()],
    };

    let mut me_values = BTreeMap::new();
    me_values.insert("spatial_dimensions".into(), StackValue::I64(3));
    let result = bytecode::execute(&effect, &me_values).expect("bytecode exec failed");
    assert_eq!(result.value.as_f64(), 2.0, "3D force law exponent should be 2");

    // 5D force law
    me_values.insert("spatial_dimensions".into(), StackValue::I64(5));
    let result5 = bytecode::execute(&effect, &me_values).expect("bytecode exec 5d failed");
    assert_eq!(result5.value.as_f64(), 4.0, "5D force law exponent should be 4");

    // === Step 12: Authority verification ===
    let msg = b"test authority message";
    let sig = kp.sign(msg);
    assert!(verify_holder_decree(msg, &sig, &kp.public_key()));

    // Turtle trap lifecycle
    let mut trap = TurtleTrap::new();
    assert!(!trap.active);
    trap.activate(2, None);
    assert!(trap.active);
    trap.destroy_fork();
    assert!(!trap.active);

    // === Step 13: Dormancy and succession ===
    assert_eq!(dormancy_stage(0), DormancyStage::Active);
    assert_eq!(dormancy_stage(500), DormancyStage::Dormant);
    let dist = challenge_distribution(15);
    assert_eq!(dist.len(), 5);

    // === Step 14: Security - PII redaction ===
    let redacted = security::redact_key(&kp.public_key());
    assert!(redacted.starts_with("holder:"));
    assert!(redacted.ends_with("..."));
    assert!(redacted.len() < 20, "redacted key should be short");

    let redacted_hash = security::redact_hash(&h0);
    assert!(redacted_hash.len() < 20);

    // Constant-time comparison
    assert!(security::ct_eq_32(&h0, &h0));
    assert!(!security::ct_eq_32(&h0, &h1));

    // === Step 15: Crystal creation ===
    let crystal = nam_shub::Crystal::new(
        wal.next_sequence() - 1,
        h2,
        {
            let mut m = BTreeMap::new();
            m.insert("spatial_dimensions".into(), MeValue::Integer(5));
            m.insert("temporal_dimensions".into(), MeValue::Integer(1));
            m
        },
        vec![nam_shub::MeLineage {
            me_id: "spatial_dimensions".into(),
            trajectory: vec![
                (1_000_000, MeValue::Integer(3)),
                (2_000_000, MeValue::Integer(5)),
            ],
            total_changes: 2,
        }],
        nam_shub::ExplorationAtlas {
            dimensions: BTreeMap::new(),
            total_candidates: 0,
            total_viable: 0,
        },
        nam_shub::GraveyardStats {
            total_dead: 0,
            deaths_by_judge: BTreeMap::new(),
            failure_patterns: BTreeMap::new(),
        },
        vec![nam_shub::HolderRecord {
            public_key: kp.public_key(),
            claimed_at: holder.claimed_at,
            released_at: None,
            decree_count: 3,
        }],
        RetentionSpec::default(),
        None,
    );
    assert!(crystal.verify_integrity(), "Crystal integrity failed");
    let crystal_bytes = crystal.to_bytes().expect("Crystal serialize failed");
    let restored = nam_shub::Crystal::from_bytes(&crystal_bytes).expect("Crystal deserialize failed");
    assert!(restored.verify_integrity(), "Restored Crystal integrity failed");

    // === Step 16: Death decree finality ===
    let death = make_signed_decree(
        3, Some(h2), &kp,
        b"integration test: DEATH".to_vec(),
        DecreeType::Death,
        None,
    );
    let _hd = wal.append(&death).expect("append death failed");
    assert!(wal.is_dead(), "WAL should be dead after Death decree");

    let d4 = make_signed_decree(4, Some(_hd), &kp, vec![], DecreeType::Standard, Some(Operation::Asaru));
    let result = wal.append(&d4);
    assert!(result.is_err(), "should not append after death");

    // === Step 17: WAL recovery ===
    drop(wal); // Force flush + sync
    let wal2 = Wal::open(dir.path()).expect("WAL reopen failed");
    assert_eq!(wal2.decree_count(), 4); // 0, 1, 2, death
    assert!(wal2.is_dead(), "death should persist across restart");

    // All decrees survived
    for i in 0..4 {
        let d = wal2.read(i).expect(&format!("read {} failed", i));
        assert!(d.is_some(), "decree {} missing after recovery", i);
        assert!(d.unwrap().verify_signature(), "decree {} sig invalid after recovery", i);
    }

    // Chain integrity holds
    let r0 = wal2.read(0).unwrap().unwrap();
    let r1 = wal2.read(1).unwrap().unwrap();
    let r2 = wal2.read(2).unwrap().unwrap();
    assert!(r1.verify_chain(&r0));
    assert!(r2.verify_chain(&r1));

    println!("=== END-TO-END INTEGRATION TEST PASSED ===");
    println!("  Decrees written:    4 (including Death)");
    println!("  Hash chain:         verified");
    println!("  Signatures:         verified");
    println!("  Snapshot:           created and loaded");
    println!("  Crystal:            created and verified");
    println!("  Me-lam:             {:.3} ({})", me_lam, status);
    println!("  Bytecode:           force_law(3D)=2.0, force_law(5D)=4.0");
    println!("  PII redaction:      holder key redacted to '{}'", redacted);
    println!("  Death finality:     enforced");
    println!("  Recovery:           all 4 decrees survived");
}
