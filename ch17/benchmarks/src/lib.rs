//! The same computations written as loops and as iterator chains, so the
//! benchmarks can compare them.

/// The sum of the squares of the even numbers, with a loop.
pub fn sum_even_squares_loop(numbers: &[u64]) -> u64 {
    let mut total = 0;
    for &n in numbers {
        if n % 2 == 0 {
            total += n * n;
        }
    }
    total
}

/// The same, as an iterator chain.
pub fn sum_even_squares_iter(numbers: &[u64]) -> u64 {
    numbers
        .iter()
        .filter(|&&n| n % 2 == 0)
        .map(|&n| n * n)
        .sum()
}

/// A dot product with indexing.
pub fn dot_indexed(a: &[f32], b: &[f32]) -> f32 {
    let mut total = 0.0;
    for i in 0..a.len().min(b.len()) {
        total += a[i] * b[i];
    }
    total
}

/// The same, with `zip`.
pub fn dot_zip(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_versions_agree() {
        let numbers: Vec<u64> = (0..1000).collect();
        assert_eq!(
            sum_even_squares_loop(&numbers),
            sum_even_squares_iter(&numbers)
        );
        let a: Vec<f32> = (0..100).map(|i| i as f32 * 0.5).collect();
        let b: Vec<f32> = (0..100).map(|i| 1.0 - i as f32 * 0.01).collect();
        assert_eq!(dot_indexed(&a, &b), dot_zip(&a, &b));
    }
}
