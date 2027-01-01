//! Criterion benchmarks for Apsu WAL operations.
//!
//! Validates v4.1 performance targets:
//! - Decree append:       < 75 us (with batched fsync)
//! - Decree read (index): < 30 us
//! - Chain verify:        < 5 us per decree
//! - Index lookup:        < 1 us
//! - Snapshot create:     < 200 ms for 10K decrees

use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};
use apsu::decree::{Decree, DecreeType, Operation};
use apsu::wal::Wal;
use apsu::index::{DecreeLocation, Index};

fn make_decree(seq: u64, parent: Option<[u8; 32]>) -> Decree {
    let kp = nammu::sign::Keypair::from_seed(&[1u8; 32]);
    let mut d = Decree {
        sequence: seq,
        timestamp_nanos: 1_700_000_000_000_000_000 + seq,
        decree_type: DecreeType::Standard,
        spec_major: 1,
        spec_minor: 0,
        operation: Some(Operation::Asaru),
        parent_hash: parent,
        holder_key: kp.public_key(),
        payload: vec![0xABu8; 256], // Typical decree payload
        signature: [0u8; 64],
    };
    let signable = d.signable_bytes();
    d.signature = kp.sign(&signable);
    d
}

fn bench_wal_append(c: &mut Criterion) {
    let dir = tempfile::tempdir().unwrap();
    let mut wal = Wal::open(dir.path()).unwrap();
    let mut parent = None;

    // Pre-fill with 100 decrees so we're not measuring cold-start
    for i in 0..100 {
        let d = make_decree(i, parent);
        let h = wal.append(&d).unwrap();
        parent = Some(h);
    }

    let mut seq = 100u64;
    c.bench_function("wal_append_256B_payload", |b| {
        b.iter(|| {
            let d = make_decree(seq, parent);
            let h = wal.append(&d).unwrap();
            parent = Some(h);
            seq += 1;
        })
    });
}

fn bench_wal_read_sequential(c: &mut Criterion) {
    let dir = tempfile::tempdir().unwrap();
    let mut wal = Wal::open(dir.path()).unwrap();
    let mut parent = None;

    for i in 0..1000 {
        let d = make_decree(i, parent);
        let h = wal.append(&d).unwrap();
        parent = Some(h);
    }

    c.bench_function("wal_read_from_1000", |b| {
        let mut idx = 0u64;
        b.iter(|| {
            let _ = wal.read(idx % 1000);
            idx += 1;
        })
    });
}

fn bench_decree_hash(c: &mut Criterion) {
    let d = make_decree(0, None);
    c.bench_function("decree_hash", |b| {
        b.iter(|| d.hash())
    });
}

fn bench_decree_signable_bytes(c: &mut Criterion) {
    let d = make_decree(0, None);
    c.bench_function("decree_signable_bytes", |b| {
        b.iter(|| d.signable_bytes())
    });
}

fn bench_decree_verify_signature(c: &mut Criterion) {
    let d = make_decree(0, None);
    c.bench_function("decree_verify_signature", |b| {
        b.iter(|| d.verify_signature())
    });
}

fn bench_decree_verify_chain(c: &mut Criterion) {
    let d0 = make_decree(0, None);
    let h0 = d0.hash();
    let d1 = make_decree(1, Some(h0));
    c.bench_function("decree_verify_chain", |b| {
        b.iter(|| d1.verify_chain(&d0))
    });
}

fn bench_index_insert(c: &mut Criterion) {
    let mut group = c.benchmark_group("index_insert");
    for count in [1000, 10_000, 100_000] {
        group.bench_with_input(
            BenchmarkId::new("insert", count),
            &count,
            |b, &count| {
                b.iter(|| {
                    let mut idx = Index::new();
                    for i in 0..count {
                        idx.insert(i, DecreeLocation { segment_number: 0, byte_offset: i * 300, entry_size: 300 }, false);
                    }
                })
            },
        );
    }
    group.finish();
}

fn bench_index_lookup(c: &mut Criterion) {
    let mut idx = Index::new();
    for i in 0..100_000 {
        idx.insert(i, DecreeLocation { segment_number: 0, byte_offset: i * 300, entry_size: 300 }, false);
    }
    c.bench_function("index_lookup_in_100K", |b| {
        let mut seq = 0u64;
        b.iter(|| {
            let _ = idx.get(seq % 100_000);
            seq += 1;
        })
    });
}

fn bench_index_memory(c: &mut Criterion) {
    let mut group = c.benchmark_group("index_memory_usage");
    for count in [1000, 10_000, 100_000] {
        group.bench_with_input(
            BenchmarkId::new("memory_bytes", count),
            &count,
            |b, &count| {
                let mut idx = Index::new();
                for i in 0..count {
                    idx.insert(i, DecreeLocation { segment_number: 0, byte_offset: i * 300, entry_size: 300 }, false);
                }
                b.iter(|| idx.memory_usage_bytes())
            },
        );
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_wal_append,
    bench_wal_read_sequential,
    bench_decree_hash,
    bench_decree_signable_bytes,
    bench_decree_verify_signature,
    bench_decree_verify_chain,
    bench_index_insert,
    bench_index_lookup,
    bench_index_memory,
);
criterion_main!(benches);
