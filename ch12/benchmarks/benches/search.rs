use std::hint::black_box;

use ch12_benchmarks::{contains_binary, contains_linear};
use criterion::{Criterion, criterion_group, criterion_main};

fn search(c: &mut Criterion) {
    let values: Vec<u32> = (0..10_000).map(|n| n * 2).collect();
    let target = 19_998; // the last element: the worst case for a linear search

    c.bench_function("linear", |b| {
        b.iter(|| contains_linear(black_box(&values), black_box(target)))
    });
    c.bench_function("binary", |b| {
        b.iter(|| contains_binary(black_box(&values), black_box(target)))
    });
}

criterion_group!(benches, search);
criterion_main!(benches);
