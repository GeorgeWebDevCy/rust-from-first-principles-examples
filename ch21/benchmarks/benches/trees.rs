//! Building and walking a tree of 100,000 nodes, linked by `Rc` or stored in an
//! arena.
use std::hint::black_box;

use ch21_benchmarks::{arena_sum, arena_tree, rc_sum, rc_tree};
use criterion::{Criterion, criterion_group, criterion_main};

const NODES: usize = 100_000;

fn trees(c: &mut Criterion) {
    let mut group = c.benchmark_group("build 100,000 nodes");
    group.bench_function("Rc and Weak", |b| b.iter(|| rc_tree(black_box(NODES))));
    group.bench_function("arena", |b| b.iter(|| arena_tree(black_box(NODES))));
    group.finish();

    let rc = rc_tree(NODES);
    let arena = arena_tree(NODES);
    let mut group = c.benchmark_group("sum 100,000 nodes");
    group.bench_function("Rc and Weak", |b| b.iter(|| rc_sum(black_box(&rc))));
    group.bench_function("arena", |b| b.iter(|| arena_sum(black_box(&arena), 0)));
    group.finish();
}

criterion_group!(benches, trees);
criterion_main!(benches);
