//! Loops against iterator chains.
use std::hint::black_box;

use ch17_benchmarks::{dot_indexed, dot_zip, sum_even_squares_iter, sum_even_squares_loop};
use criterion::{Criterion, criterion_group, criterion_main};

fn benchmarks(c: &mut Criterion) {
    let numbers: Vec<u64> = (0..10_000).collect();
    c.bench_function("even squares, loop", |b| {
        b.iter(|| sum_even_squares_loop(black_box(&numbers)))
    });
    c.bench_function("even squares, iterator", |b| {
        b.iter(|| sum_even_squares_iter(black_box(&numbers)))
    });

    let x: Vec<f32> = (0..10_000).map(|i| (i % 7) as f32).collect();
    let y: Vec<f32> = (0..10_000).map(|i| (i % 5) as f32).collect();
    c.bench_function("dot, indexed", |b| {
        b.iter(|| dot_indexed(black_box(&x), black_box(&y)))
    });
    c.bench_function("dot, zip", |b| {
        b.iter(|| dot_zip(black_box(&x), black_box(&y)))
    });
}

criterion_group!(benches, benchmarks);
criterion_main!(benches);
