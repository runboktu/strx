use criterion::{black_box, criterion_group, criterion_main, Criterion};
use strx::ops::encode::{self, EncodingFormat};

fn bench_encode(c: &mut Criterion) {
    let input = "hello world";

    c.bench_function("encode_base64", |b| {
        b.iter(|| encode::encode(black_box(input), &EncodingFormat::Base64))
    });

    c.bench_function("encode_hex", |b| {
        b.iter(|| encode::encode(black_box(input), &EncodingFormat::Hex))
    });
}

criterion_group!(benches, bench_encode);
criterion_main!(benches);
