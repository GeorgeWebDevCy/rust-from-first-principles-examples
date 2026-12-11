//! Counting primes three ways, for the benchmark: on one thread, on scoped threads
//! each given an equal range, and with rayon.
use std::thread;

use rayon::prelude::*;

/// Trial division: slow on purpose, and slower for larger numbers.
pub fn is_prime(n: u64) -> bool {
    n >= 2
        && (2..)
            .take_while(|d| d * d <= n)
            .all(|d| !n.is_multiple_of(d))
}

/// The number of primes up to `limit`, on one thread.
pub fn count_sequential(limit: u64) -> usize {
    (1..=limit).filter(|&n| is_prime(n)).count()
}

/// The same count, splitting `1..=limit` into `threads` equal ranges.
pub fn count_scoped(limit: u64, threads: u64) -> usize {
    let size = limit.div_ceil(threads);
    thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|i| {
                let start = i * size + 1;
                let end = ((i + 1) * size).min(limit);
                s.spawn(move || (start..=end).filter(|&n| is_prime(n)).count())
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

/// The same count with rayon, which splits the range and balances the work.
pub fn count_rayon(limit: u64) -> usize {
    (1..=limit).into_par_iter().filter(|&n| is_prime(n)).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_three_agree() {
        assert_eq!(count_sequential(10_000), 1_229);
        for threads in [1, 3, 16] {
            assert_eq!(count_scoped(10_000, threads), 1_229);
        }
        assert_eq!(count_rayon(10_000), 1_229);
    }
}
