//! How long 1,000 lookups take in four collections of 10,000 numbers, and how
//! long it takes to empty a queue from the front.
use std::collections::{BTreeSet, HashSet, VecDeque};
use std::hint::black_box;

use ch18_benchmarks::numbers;
use criterion::{Criterion, criterion_group, criterion_main};

fn lookups(c: &mut Criterion) {
    let values = numbers(10_000);
    // Half the queries are present, half aren't.
    let queries: Vec<u64> = values
        .iter()
        .step_by(20)
        .flat_map(|&v| [v, v + 1_000_003])
        .collect();

    let unsorted = values.clone();
    let mut sorted = values.clone();
    sorted.sort_unstable();
    let hashed: HashSet<u64> = values.iter().copied().collect();
    let ordered: BTreeSet<u64> = values.iter().copied().collect();

    let mut group = c.benchmark_group("1,000 lookups in 10,000");
    group.bench_function("Vec::contains", |b| {
        b.iter(|| queries.iter().filter(|q| unsorted.contains(q)).count())
    });
    group.bench_function("sorted Vec, binary_search", |b| {
        b.iter(|| {
            queries
                .iter()
                .filter(|q| sorted.binary_search(q).is_ok())
                .count()
        })
    });
    group.bench_function("HashSet::contains", |b| {
        b.iter(|| queries.iter().filter(|q| hashed.contains(q)).count())
    });
    group.bench_function("BTreeSet::contains", |b| {
        b.iter(|| queries.iter().filter(|q| ordered.contains(q)).count())
    });
    group.finish();

    let mut group = c.benchmark_group("empty a queue of 10,000");
    group.bench_function("Vec::remove(0)", |b| {
        b.iter(|| {
            let mut queue = values.clone();
            while !queue.is_empty() {
                black_box(queue.remove(0));
            }
        })
    });
    group.bench_function("VecDeque::pop_front", |b| {
        b.iter(|| {
            let mut queue: VecDeque<u64> = values.iter().copied().collect();
            while let Some(value) = queue.pop_front() {
                black_box(value);
            }
        })
    });
    group.finish();
}

criterion_group!(benches, lookups);
criterion_main!(benches);
