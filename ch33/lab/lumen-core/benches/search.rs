//! How long indexing and querying take on a generated corpus.
use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use lumen_core::parallel::default_jobs;
use lumen_core::tokens::{Token, tokenize};
use lumen_core::topk::top_k;
use lumen_core::{Index, Query, Words, store};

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

/// Lab 16's tokenizer, with nested loops, kept as a baseline for the iterator version.
fn tokenize_loops(text: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    for (line_index, line) in text.lines().enumerate() {
        let mut start: Option<usize> = None;
        for (i, c) in line.char_indices() {
            match (c.is_alphanumeric(), start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    tokens.push(token(line, s, i, line_index));
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(s) = start {
            tokens.push(token(line, s, line.len(), line_index));
        }
    }
    tokens
}

fn token(line: &str, start: usize, end: usize, line_index: usize) -> Token<'_> {
    Token {
        text: &line[start..end],
        line: line_index + 1,
        column: line[..start].chars().count() + 1,
    }
}

fn benchmarks(c: &mut Criterion) {
    let documents = corpus();
    assert_eq!(tokenize(&documents[0]), tokenize_loops(&documents[0]));
    c.bench_function("tokenize 200 documents, loops", |b| {
        b.iter(|| {
            let mut count = 0;
            for text in &documents {
                count += tokenize_loops(black_box(text)).len();
            }
            count
        })
    });
    c.bench_function("tokenize 200 documents, iterators", |b| {
        b.iter(|| {
            let mut count = 0;
            for text in &documents {
                count += tokenize(black_box(text)).len();
            }
            count
        })
    });

    // The same 2,000 words as one line and as 40 lines of 50: if tokenizing took
    // time in proportion to the words, these would take the same time.
    let words: Vec<String> = (0..2000).map(|i| format!("w{}", i % 1000)).collect();
    let one_line = words.join(" ");
    let many_lines = words
        .chunks(50)
        .map(|line| line.join(" "))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(tokenize(&one_line).len(), tokenize(&many_lines).len());
    let mut group = c.benchmark_group("tokenize 2,000 words");
    group.bench_function("on one line", |b| {
        b.iter(|| tokenize(black_box(&one_line)).len())
    });
    group.bench_function("on 40 lines", |b| {
        b.iter(|| tokenize(black_box(&many_lines)).len())
    });
    group.finish();

    c.bench_function("index 200 documents", |b| {
        b.iter(|| {
            let mut index = Index::new();
            for (i, text) in documents.iter().enumerate() {
                index.add(&format!("{i}.txt"), text.clone());
            }
            black_box(index.term_count())
        })
    });

    // The same documents, analysed on several threads and inserted in order.
    let named: Vec<(String, String)> = documents
        .iter()
        .enumerate()
        .map(|(i, text)| (format!("{i}.txt"), text.clone()))
        .collect();
    println!("available parallelism: {}", default_jobs());
    let mut group = c.benchmark_group("index 200 documents with add_all");
    for jobs in [1, 2, 4, 8, 16] {
        group.bench_function(format!("{jobs} jobs"), |b| {
            b.iter(|| {
                let mut index = Index::new();
                index.add_all(black_box(named.clone()), jobs);
                black_box(index.term_count())
            })
        });
    }
    group.finish();

    let mut index = Index::new();
    for (i, text) in documents.iter().enumerate() {
        index.add(&format!("{i}.txt"), text.clone());
    }
    let query = Query::parse("(w1 OR w2) AND NOT (w3 OR w4)").unwrap();
    c.bench_function("run a query", |b| {
        b.iter(|| black_box(query.run(black_box(&index))))
    });

    // Loading a saved index, against building it again from the text.
    let folder = tempfile::tempdir().unwrap();
    let saved = folder.path().join("index.json");
    store::save(&index, &saved).unwrap();
    println!(
        "saved index: {} KB, from {} KB of text",
        std::fs::metadata(&saved).unwrap().len() / 1024,
        documents.iter().map(String::len).sum::<usize>() / 1024
    );
    c.bench_function("load a saved index of 200 documents", |b| {
        b.iter(|| store::load(black_box(&saved), Words).unwrap())
    });

    let ids = query.run(&index);
    c.bench_function("rank the matches like a document", |b| {
        b.iter(|| black_box(index.rank_like(black_box(&ids), &documents[0])))
    });

    // 100,000 scores, as a large corpus might produce, and the best 10 of them.
    let mut state: u64 = 7;
    let scores: Vec<u64> = (0..100_000)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            state >> 33
        })
        .collect();
    let mut sorted = scores.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(top_k(scores.iter().copied(), 10), sorted[..10]);
    let mut group = c.benchmark_group("best 10 of 100,000 scores");
    group.bench_function("sort, then truncate", |b| {
        b.iter(|| {
            let mut all = black_box(&scores).clone();
            all.sort_unstable_by(|a, b| b.cmp(a));
            all.truncate(10);
            all
        })
    });
    group.bench_function("top_k with a heap", |b| {
        b.iter(|| top_k(black_box(&scores).iter().copied(), 10))
    });
    group.finish();
}

criterion_group!(benches, benchmarks);
criterion_main!(benches);
