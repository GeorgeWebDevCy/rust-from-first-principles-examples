//! Floating-point numbers in practice: rounding, sums that drift, subtraction that
//! cancels, comparing with a tolerance, and NaN.

fn representation() {
    println!("0.1 + 0.2 = {:?}", 0.1 + 0.2);
    println!("0.1 + 0.2 == 0.3? {}", 0.1 + 0.2 == 0.3);
    println!("0.1 as f32 is really {:.20}", 0.1f32);
    // An f32 has 24 bits of precision: past 2^24, not every whole number exists.
    println!("16_777_217 as f32: {}", 16_777_217.0f32);
    println!(
        "f32 epsilon {:e}, f64 epsilon {:e}",
        f32::EPSILON,
        f64::EPSILON
    );
}

/// Adds with a running correction for the bits each addition loses (Kahan's method).
fn kahan_sum(values: impl IntoIterator<Item = f32>) -> f32 {
    let mut sum = 0.0f32;
    let mut lost = 0.0f32;
    for value in values {
        let corrected = value - lost;
        let next = sum + corrected;
        // `(next - sum)` is what was actually added; the difference is what wasn't.
        lost = (next - sum) - corrected;
        sum = next;
    }
    sum
}

fn sums() {
    let n = 10_000_000;
    let naive: f32 = (0..n).map(|_| 0.1f32).sum();
    let wide: f64 = (0..n).map(|_| 0.1f64).sum();
    let kahan = kahan_sum((0..n).map(|_| 0.1f32));
    println!("0.1 added 10 million times, f32: {naive}");
    println!("the same in f64: {wide}");
    println!("f32 with Kahan summation: {kahan}");
}

/// Variance from the sum of squares: one pass, and badly wrong for large values.
fn variance_naive(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    let sum: f64 = values.iter().sum();
    let sum_squares: f64 = values.iter().map(|x| x * x).sum();
    (sum_squares - sum * sum / n) / (n - 1.0)
}

/// Variance in two passes: the mean first, then the squared differences from it.
fn variance_two_pass(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    values.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0)
}

/// Welford's method: one pass, updating the mean and the squared differences as each
/// value arrives, so it works on a stream.
fn variance_welford(values: &[f64]) -> f64 {
    let (mut count, mut mean, mut squares) = (0.0, 0.0, 0.0);
    for &x in values {
        count += 1.0;
        let delta = x - mean;
        mean += delta / count;
        squares += delta * (x - mean);
    }
    squares / (count - 1.0)
}

fn cancellation() {
    let small = [4.0, 7.0, 13.0, 16.0];
    let large = small.map(|x| x + 1e9);
    println!("variance of {small:?}: {}", variance_naive(&small));
    println!("the same values plus 1e9:");
    println!("  sum of squares: {}", variance_naive(&large));
    println!("  two passes:     {}", variance_two_pass(&large));
    println!("  Welford:        {}", variance_welford(&large));
}

/// Whether two numbers are equal to within a relative tolerance.
fn close(a: f64, b: f64, tolerance: f64) -> bool {
    a == b || (a - b).abs() <= tolerance * a.abs().max(b.abs())
}

fn comparing() {
    let total = 0.1 + 0.2;
    println!("close(0.1 + 0.2, 0.3)? {}", close(total, 0.3, 1e-12));
    println!("close(1e-20, 2e-20)? {}", close(1e-20, 2e-20, 1e-12));
    println!("2.5 rounds to {} (half away from zero)", 2.5f64.round());
    println!("2.5 rounds to {} (half to even)", 2.5f64.round_ties_even());
}

fn nan() {
    let nan = (-1.0f64).sqrt();
    let other = f64::NAN;
    println!("sqrt(-1) = {nan}; NaN == NaN? {}", nan == other);
    println!("NaN < 1? {}; NaN > 1? {}", nan < 1.0, nan > 1.0);
    println!("partial_cmp: {:?}", nan.partial_cmp(&1.0));
    println!("max(NaN, 1) = {}", nan.max(1.0));

    let mut readings = vec![2.5, f64::NAN, -1.0, 7.0];
    readings.sort_by(f64::total_cmp);
    println!("sorted with total_cmp: {readings:?}");
    let valid: Vec<f64> = readings.into_iter().filter(|x| !x.is_nan()).collect();
    println!("without NaN: {valid:?}");
}

fn integers() {
    let counts: Vec<i32> = vec![2_000_000_000, 2_000_000_000];
    let checked = counts.iter().try_fold(0i32, |a, &b| a.checked_add(b));
    println!("checked i32 sum: {checked:?}");
    let total: i64 = counts.iter().map(|&c| i64::from(c)).sum();
    println!(
        "i64 sum: {total}; mean {}",
        total as f64 / counts.len() as f64
    );
}

fn main() {
    representation();
    sums();
    cancellation();
    comparing();
    nan();
    integers();
}
