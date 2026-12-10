//! How long indexing and querying take on a generated corpus.
use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use lumen_core::{Index, Query};

/// 200 documents of 500 words each, drawn from a 1,000-word vocabulary.
fn corpus() -> Vec<String> {
    let mut state: u64 = 42;
    let mut next = move || {
        // A small linear congruential generator, so the corpus is the same every run.
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) % 1000
    };
    (0..200)
        .map(|_| (0..500).map(|_| format!("w{} ", next())).collect())
        .collect()
}

fn benchmarks(c: &mut Criterion) {
    let documents = corpus();
    c.bench_function("index 200 documents", |b| {
        b.iter(|| {
            let mut index = Index::new();
            for (i, text) in documents.iter().enumerate() {
                index.add(&format!("{i}.txt"), text.clone());
            }
            black_box(index.term_count())
        })
    });

    let mut index = Index::new();
    for (i, text) in documents.iter().enumerate() {
        index.add(&format!("{i}.txt"), text.clone());
    }
    let query = Query::parse("(w1 OR w2) AND NOT (w3 OR w4)").unwrap();
    c.bench_function("run a query", |b| {
        b.iter(|| black_box(query.run(black_box(&index))))
    });
}

criterion_group!(benches, benchmarks);
criterion_main!(benches);
