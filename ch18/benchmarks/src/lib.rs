//! Data for the lookup and queue benchmarks.

/// `n` distinct pseudo-random numbers, the same every run.
pub fn numbers(n: usize) -> Vec<u64> {
    let mut state: u64 = 7;
    (0..n)
        .map(|i| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            // Mix in `i` so the values are distinct.
            (state >> 20) * 16 + i as u64 % 16
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn numbers_are_distinct_and_repeatable() {
        let a = numbers(10_000);
        assert_eq!(a, numbers(10_000));
        assert_eq!(a.iter().collect::<HashSet<_>>().len(), a.len());
    }
}
