//! Criterion benchmarks for Nammu cryptographic primitives.
//!
//! Validates v4.1 performance targets:
//! - BLAKE3 hash:       < 1 us for 1 KB
//! - Ed25519 sign:      < 60 us
//! - Ed25519 verify:    < 100 us
//! - XChaCha20 seal:    < 5 us for 1 KB
//! - XChaCha20 open:    < 5 us for 1 KB
//! - Argon2id derive:   < 500 ms (high cost intentional)
//! - Entropy fill:      < 1 us for 32 bytes

use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use nammu::entropy;
use nammu::hash;
use nammu::sign::Keypair;
use nammu::seal;

fn bench_blake3_hash(c: &mut Criterion) {
    let mut group = c.benchmark_group("blake3_hash");
    for size in [32, 256, 1024, 4096, 16384, 65536] {
        let data = vec![0xABu8; size];
        group.throughput(Throughput::Bytes(size as u64));
        group.bench_with_input(
            BenchmarkId::new("hash", size),
            &data,
            |b, data| b.iter(|| hash::hash(data)),
        );
    }
    group.finish();
}

fn bench_blake3_streaming(c: &mut Criterion) {
    let data = vec![0xCDu8; 65536];
    let chunks: Vec<&[u8]> = data.chunks(4096).collect();
    c.bench_function("blake3_streaming_64KB_4KB_chunks", |b| {
        b.iter(|| {
            let mut hasher = hash::StreamingHasher::new();
            for chunk in &chunks {
                hasher.update(chunk);
            }
            hasher.finalize()
        })
    });
}

fn bench_blake3_keyed(c: &mut Criterion) {
    let key = [0x42u8; 32];
    let data = vec![0xEFu8; 1024];
    c.bench_function("blake3_keyed_1KB", |b| {
        b.iter(|| hash::keyed_hash(&key, &data))
    });
}

fn bench_blake3_verify(c: &mut Criterion) {
    let data = vec![0x12u8; 1024];
    let expected = hash::hash(&data);
    c.bench_function("blake3_verify_1KB", |b| {
        b.iter(|| hash::verify(&data, &expected))
    });
}

fn bench_ed25519_keygen(c: &mut Criterion) {
    c.bench_function("ed25519_keygen", |b| {
        b.iter(|| Keypair::generate().unwrap())
    });
}

fn bench_ed25519_sign(c: &mut Criterion) {
    let kp = Keypair::generate().unwrap();
    let msg = vec![0xAAu8; 256];
    c.bench_function("ed25519_sign_256B", |b| {
        b.iter(|| kp.sign(&msg))
    });
}

fn bench_ed25519_verify(c: &mut Criterion) {
    let kp = Keypair::generate().unwrap();
    let msg = vec![0xBBu8; 256];
    let sig = kp.sign(&msg);
    let pk = kp.public_key();
    c.bench_function("ed25519_verify_256B", |b| {
        b.iter(|| nammu::sign::verify_bool(&msg, &pk, &sig))
    });
}

fn bench_xchacha20_seal(c: &mut Criterion) {
    let mut group = c.benchmark_group("xchacha20_seal");
    let key = seal::generate_key().unwrap();
    for size in [64, 256, 1024, 4096, 16384] {
        let plaintext = vec![0xCCu8; size];
        group.throughput(Throughput::Bytes(size as u64));
        group.bench_with_input(
            BenchmarkId::new("seal", size),
            &plaintext,
            |b, pt| b.iter(|| seal::seal(&key, pt).unwrap()),
        );
    }
    group.finish();
}

fn bench_xchacha20_open(c: &mut Criterion) {
    let mut group = c.benchmark_group("xchacha20_open");
    let key = seal::generate_key().unwrap();
    for size in [64, 256, 1024, 4096, 16384] {
        let plaintext = vec![0xDDu8; size];
        let ciphertext = seal::seal(&key, &plaintext).unwrap();
        group.throughput(Throughput::Bytes(size as u64));
        group.bench_with_input(
            BenchmarkId::new("open", size),
            &ciphertext,
            |b, ct| b.iter(|| seal::open(&key, ct).unwrap()),
        );
    }
    group.finish();
}

fn bench_entropy_fill(c: &mut Criterion) {
    let mut group = c.benchmark_group("entropy_fill");
    for size in [32, 256, 1024, 4096] {
        let mut buf = vec![0u8; size];
        group.throughput(Throughput::Bytes(size as u64));
        group.bench_with_input(
            BenchmarkId::new("fill", size),
            &size,
            |b, _| b.iter(|| entropy::fill_random(&mut buf)),
        );
    }
    group.finish();
}

fn bench_hash_many(c: &mut Criterion) {
    let a = [0x11u8; 32];
    let b = [0x22u8; 32];
    let d = [0x33u8; 64];
    c.bench_function("blake3_hash_many_3_inputs", |b_iter| {
        b_iter.iter(|| hash::hash_many(&[&a, &b, &d]))
    });
}

criterion_group!(
    benches,
    bench_blake3_hash,
    bench_blake3_streaming,
    bench_blake3_keyed,
    bench_blake3_verify,
    bench_ed25519_keygen,
    bench_ed25519_sign,
    bench_ed25519_verify,
    bench_xchacha20_seal,
    bench_xchacha20_open,
    bench_entropy_fill,
    bench_hash_many,
);
criterion_main!(benches);
