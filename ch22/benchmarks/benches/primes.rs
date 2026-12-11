//! Counting the primes up to 2,000,000 on one thread, on scoped threads with equal
//! ranges, and with rayon.
use std::hint::black_box;
use std::thread;

use ch22_benchmarks::{count_rayon, count_scoped, count_sequential};
use criterion::{Criterion, criterion_group, criterion_main};

const LIMIT: u64 = 2_000_000;

fn primes(c: &mut Criterion) {
    let threads = thread::available_parallelism().map_or(1, |n| n.get() as u64);
    println!("available parallelism: {threads}");
    let mut group = c.benchmark_group("primes up to 2,000,000");
    group.sample_size(20);
    group.bench_function("one thread", |b| {
        b.iter(|| count_sequential(black_box(LIMIT)))
    });
    group.bench_function("scoped threads, equal ranges", |b| {
        b.iter(|| count_scoped(black_box(LIMIT), threads))
    });
    group.bench_function("rayon", |b| b.iter(|| count_rayon(black_box(LIMIT))));
    group.finish();
}

criterion_group!(benches, primes);
criterion_main!(benches);
