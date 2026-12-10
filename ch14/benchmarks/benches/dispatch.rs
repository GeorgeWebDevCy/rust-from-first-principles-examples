//! Static against dynamic dispatch, on 1,000 circles.
use std::hint::black_box;

use ch14_benchmarks::{circles, total_dynamic, total_static};
use criterion::{Criterion, criterion_group, criterion_main};

fn dispatch(c: &mut Criterion) {
    let (plain, boxed) = circles(1000);
    c.bench_function("static", |b| b.iter(|| total_static(black_box(&plain))));
    c.bench_function("dynamic", |b| b.iter(|| total_dynamic(black_box(&boxed))));
}

criterion_group!(benches, dispatch);
criterion_main!(benches);
