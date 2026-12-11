//! Chapter 28: the same work done in ways the processor finds easier or harder. The
//! benchmarks in `benches/speed.rs` time each pair; the tests check they agree.

/// Adds up `values`, visiting them in the order `order` gives.
pub fn sum_in_order(values: &[u64], order: &[usize]) -> u64 {
    order.iter().map(|&i| values[i]).sum()
}

/// `0..len` shuffled, the same way every time: a Fisher-Yates shuffle driven by a
/// small xorshift generator, so the next index is nowhere near the last.
pub fn scattered_order(len: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..len).collect();
    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    for i in (1..len).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        order.swap(i, (state % (i as u64 + 1)) as usize);
    }
    order
}

/// Adds up a grid stored row after row, reading it row by row.
pub fn sum_by_rows(grid: &[f64], width: usize) -> f64 {
    let mut total = 0.0;
    for row in grid.chunks_exact(width) {
        for value in row {
            total += value;
        }
    }
    total
}

/// The same total, reading the grid column by column.
pub fn sum_by_columns(grid: &[f64], width: usize) -> f64 {
    let height = grid.len() / width;
    let mut total = 0.0;
    for column in 0..width {
        for row in 0..height {
            total += grid[row * width + column];
        }
    }
    total
}

/// A dot product with indexes: every `b[i]` is checked against `b`'s length.
pub fn dot_indexed(a: &[f32], b: &[f32]) -> f32 {
    let mut total = 0.0;
    for i in 0..a.len() {
        total += a[i] * b[i];
    }
    total
}

/// The same with iterators: `zip` stops at the shorter slice, so nothing is checked.
pub fn dot_zip(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Whole numbers this time, which the compiler may add in any order: with indexes,
/// a bounds check on every `b[i]`.
pub fn checksum_indexed(a: &[u32], b: &[u32]) -> u32 {
    let mut total = 0u32;
    for i in 0..a.len() {
        total = total.wrapping_add(a[i].wrapping_mul(b[i]));
    }
    total
}

/// The same with `zip`: no checks, so the loop can use SIMD instructions.
pub fn checksum_zip(a: &[u32], b: &[u32]) -> u32 {
    a.iter()
        .zip(b)
        .fold(0u32, |total, (x, y)| total.wrapping_add(x.wrapping_mul(*y)))
}

/// Eight running totals instead of one, so the processor can work on eight pairs at
/// once with SIMD instructions. The result may differ from the others in the last
/// bits, because the additions happen in a different order.
pub fn dot_lanes(a: &[f32], b: &[f32]) -> f32 {
    let len = a.len().min(b.len());
    let (a, b) = (&a[..len], &b[..len]);
    let mut lanes = [0.0f32; 8];
    let a_chunks = a.chunks_exact(8);
    let b_chunks = b.chunks_exact(8);
    let tail: f32 = a_chunks
        .remainder()
        .iter()
        .zip(b_chunks.remainder())
        .map(|(x, y)| x * y)
        .sum();
    for (x, y) in a_chunks.zip(b_chunks) {
        for lane in 0..8 {
            lanes[lane] += x[lane] * y[lane];
        }
    }
    lanes.iter().sum::<f32>() + tail
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_order_gives_the_same_sum() {
        let values: Vec<u64> = (0..1000).collect();
        let order = scattered_order(values.len());
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..1000).collect::<Vec<_>>());
        let in_order: Vec<usize> = (0..1000).collect();
        assert_eq!(
            sum_in_order(&values, &order),
            sum_in_order(&values, &in_order)
        );
    }

    #[test]
    fn rows_and_columns_agree() {
        let grid: Vec<f64> = (0..12).map(f64::from).collect();
        assert_eq!(sum_by_rows(&grid, 4), 66.0);
        assert_eq!(sum_by_columns(&grid, 4), 66.0);
    }

    #[test]
    fn checksums_agree() {
        let a: Vec<u32> = (0..1003u32)
            .map(|i| i.wrapping_mul(2_654_435_761))
            .collect();
        let b: Vec<u32> = (0..1003).map(|i| i ^ 0x5bd1_e995).collect();
        assert_eq!(checksum_indexed(&a, &b), checksum_zip(&a, &b));
    }

    #[test]
    fn dot_products_agree() {
        let a: Vec<f32> = (0..1003).map(|i| (i % 7) as f32).collect();
        let b: Vec<f32> = (0..1003).map(|i| (i % 5) as f32).collect();
        let expected = dot_indexed(&a, &b);
        assert_eq!(dot_zip(&a, &b), expected);
        // Small whole numbers add up exactly in any order.
        assert_eq!(dot_lanes(&a, &b), expected);
    }
}
