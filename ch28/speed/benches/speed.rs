//! Each group times two or three ways of doing the same work.
use std::hint::black_box;

use ch28_speed::{
    checksum_indexed, checksum_zip, dot_indexed, dot_lanes, dot_zip, scattered_order,
    sum_by_columns, sum_by_rows, sum_in_order,
};
use criterion::{Criterion, criterion_group, criterion_main};

fn memory_order(c: &mut Criterion) {
    // 32 MB of numbers: more than the processor's caches hold.
    let len = 4 * 1024 * 1024;
    let values: Vec<u64> = (0..len as u64).collect();
    let in_order: Vec<usize> = (0..len).collect();
    let scattered = scattered_order(len);
    let mut group = c.benchmark_group("sum 4M numbers");
    group.bench_function("in order", |b| {
        b.iter(|| sum_in_order(black_box(&values), black_box(&in_order)))
    });
    group.bench_function("scattered", |b| {
        b.iter(|| sum_in_order(black_box(&values), black_box(&scattered)))
    });
    group.finish();

    let width = 2048;
    let grid: Vec<f64> = (0..width * width).map(|i| (i % 100) as f64).collect();
    let mut group = c.benchmark_group("sum a 2048x2048 grid");
    group.bench_function("by rows", |b| {
        b.iter(|| sum_by_rows(black_box(&grid), width))
    });
    group.bench_function("by columns", |b| {
        b.iter(|| sum_by_columns(black_box(&grid), width))
    });
    group.finish();
}

fn bounds_checks(c: &mut Criterion) {
    let a: Vec<u32> = (0..4096u32)
        .map(|i| i.wrapping_mul(2_654_435_761))
        .collect();
    let b: Vec<u32> = (0..4096).map(|i| i ^ 0x5bd1_e995).collect();
    let mut group = c.benchmark_group("checksum of 4,096 pairs");
    group.bench_function("indexed", |bench| {
        bench.iter(|| checksum_indexed(black_box(&a), black_box(&b)))
    });
    group.bench_function("zip", |bench| {
        bench.iter(|| checksum_zip(black_box(&a), black_box(&b)))
    });
    group.finish();
}

fn dot_products(c: &mut Criterion) {
    // 4,096 pairs: small enough to stay in the fastest cache.
    let a: Vec<f32> = (0..4096).map(|i| (i % 7) as f32).collect();
    let b: Vec<f32> = (0..4096).map(|i| (i % 5) as f32).collect();
    let mut group = c.benchmark_group("dot product of 4,096 pairs");
    group.bench_function("indexed", |bench| {
        bench.iter(|| dot_indexed(black_box(&a), black_box(&b)))
    });
    group.bench_function("zip", |bench| {
        bench.iter(|| dot_zip(black_box(&a), black_box(&b)))
    });
    group.bench_function("eight lanes", |bench| {
        bench.iter(|| dot_lanes(black_box(&a), black_box(&b)))
    });
    group.finish();
}

criterion_group!(benches, memory_order, bounds_checks, dot_products);
criterion_main!(benches);
