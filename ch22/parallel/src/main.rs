//! Data parallelism with rayon: the same iterator code, spread over every core.
use std::collections::HashMap;

use rayon::prelude::*;

fn is_prime(n: u64) -> bool {
    n >= 2
        && (2..)
            .take_while(|d| d * d <= n)
            .all(|d| !n.is_multiple_of(d))
}

fn main() {
    // Change `iter` to `par_iter`, and rayon splits the work between threads.
    let numbers: Vec<u64> = (1..=200_000).collect();
    let sequential = numbers.iter().filter(|&&n| is_prime(n)).count();
    let parallel = numbers.par_iter().filter(|&&n| is_prime(n)).count();
    println!("primes up to 200,000: {sequential} one by one, {parallel} in parallel");

    // `collect` keeps the order of the input, wherever each item was computed.
    let squares: Vec<u64> = (1..=8u64).into_par_iter().map(|n| n * n).collect();
    println!("{squares:?}");

    // Each thread folds into a map of its own; then the maps are combined in pairs.
    let lines = ["fog and ships", "ships and gulls", "fog", "gulls over fog"];
    let counts = lines
        .par_iter()
        .fold(HashMap::new, |mut counts, line| {
            for word in line.split_whitespace() {
                *counts.entry(word).or_insert(0) += 1;
            }
            counts
        })
        .reduce(HashMap::new, |mut a, b| {
            for (word, n) in b {
                *a.entry(word).or_insert(0) += n;
            }
            a
        });
    let mut counts: Vec<(&str, usize)> = counts.into_iter().collect();
    counts.sort();
    println!("{counts:?}");

    // `join` runs two closures, in parallel if a thread is free.
    let (evens, odds) = rayon::join(
        || numbers.iter().filter(|&&n| n % 2 == 0).count(),
        || numbers.iter().filter(|&&n| n % 2 == 1).count(),
    );
    println!("{evens} even and {odds} odd");

    // Sorting in parallel.
    let mut words = vec!["ships", "fog", "harbour", "gulls", "anchor"];
    words.par_sort_unstable();
    println!("{words:?}");
}
