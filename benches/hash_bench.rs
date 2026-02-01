use criterion::{black_box, criterion_group, criterion_main, Criterion};
use strx::ops::hash::{self, HashAlgorithm};

fn bench_hash(c: &mut Criterion) {
    let input = "hello world";

    c.bench_function("hash_md5", |b| {
        b.iter(|| hash::compute_hash_internal(black_box(input), &HashAlgorithm::Md5))
    });

    c.bench_function("hash_sha256", |b| {
        b.iter(|| hash::compute_hash_internal(black_box(input), &HashAlgorithm::Sha256))
    });

    c.bench_function("hash_blake3", |b| {
        b.iter(|| hash::compute_hash_internal(black_box(input), &HashAlgorithm::Blake3))
    });
}

criterion_group!(benches, bench_hash);
criterion_main!(benches);
