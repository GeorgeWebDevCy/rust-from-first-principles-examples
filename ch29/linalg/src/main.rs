//! Linear algebra with ndarray: solving a system of equations by Gaussian
//! elimination, and fitting a line to measurements by least squares.
use ndarray::{Array1, Array2, Axis, array, s};

/// Solves `a · x = b` for `x`, or returns `None` if `a` is singular (no single
/// solution). `a` must be square, with as many rows as `b` has values.
fn solve(a: &Array2<f64>, b: &Array1<f64>) -> Option<Array1<f64>> {
    let n = b.len();
    assert_eq!(a.shape(), [n, n], "a must be n by n");
    // Work on the augmented matrix [a | b], so row operations change both together.
    let mut m = Array2::zeros((n, n + 1));
    m.slice_mut(s![.., ..n]).assign(a);
    m.column_mut(n).assign(b);

    for col in 0..n {
        // Partial pivoting: use the row with the largest value in this column, so
        // that we never divide by a tiny number and magnify rounding errors.
        let pivot = (col..n).max_by(|&i, &j| m[[i, col]].abs().total_cmp(&m[[j, col]].abs()))?;
        if m[[pivot, col]].abs() < 1e-12 {
            return None;
        }
        if pivot != col {
            for k in 0..=n {
                m.swap([pivot, k], [col, k]);
            }
        }
        // Subtract multiples of the pivot row to clear the column below it.
        let pivot_row = m.row(col).to_owned();
        for row in col + 1..n {
            let factor = m[[row, col]] / pivot_row[col];
            let mut target = m.row_mut(row);
            target.scaled_add(-factor, &pivot_row);
        }
    }

    // Back substitution, from the last row up.
    let mut x = Array1::zeros(n);
    for row in (0..n).rev() {
        let known: f64 = m.slice(s![row, row + 1..n]).dot(&x.slice(s![row + 1..]));
        x[row] = (m[[row, n]] - known) / m[[row, row]];
    }
    Some(x)
}

/// The line `y = intercept + slope · x` closest to the points, by least squares:
/// it solves the normal equations `(Xᵀ X) β = Xᵀ y`.
fn fit_line(xs: &Array1<f64>, ys: &Array1<f64>) -> Option<(f64, f64)> {
    // The design matrix: a column of ones (for the intercept) and a column of xs.
    let mut design = Array2::ones((xs.len(), 2));
    design.column_mut(1).assign(xs);
    let xt = design.t();
    let beta = solve(&xt.dot(&design), &xt.dot(ys))?;
    Some((beta[0], beta[1]))
}

fn main() {
    // 2x + y - z = 8, -3x - y + 2z = -11, -2x + y + 2z = -3.
    let a = array![[2.0, 1.0, -1.0], [-3.0, -1.0, 2.0], [-2.0, 1.0, 2.0]];
    let b = array![8.0, -11.0, -3.0];
    let x = solve(&a, &b).unwrap();
    println!("solution: {x:.6}");
    println!("check, a · x: {:.6}", a.dot(&x));

    let singular = array![[1.0, 2.0], [2.0, 4.0]];
    println!("singular system: {:?}", solve(&singular, &array![1.0, 2.0]));

    // Mean sea level at a harbour, in millimetres above a fixed mark, by year.
    let years = Array1::from_iter((2015..=2024).map(f64::from));
    let level = array![7.0, 10.0, 12.5, 15.0, 19.5, 22.0, 25.5, 28.0, 31.0, 34.5];
    // Fitting against years since 2015 keeps the numbers small (see the text).
    let since = &years - 2015.0;
    let (intercept, slope) = fit_line(&since, &level).unwrap();
    println!("fit: level = {intercept:.3} + {slope:.3} × (year − 2015)");

    // The same fit against the raw years: the normal equations hold numbers near
    // 4 × 10^7, and the answer loses digits.
    let (raw_intercept, raw_slope) = fit_line(&years, &level).unwrap();
    println!("fit on raw years: level = {raw_intercept:.6} + {raw_slope:.6} × year");
    println!(
        "that predicts {:.12} mm for 2015; the first fit says {intercept:.12}",
        raw_intercept + raw_slope * 2015.0
    );

    let predicted = &since * slope + intercept;
    let residuals = &level - &predicted;
    let mean = level.mean().unwrap();
    let total = level.mapv(|y| (y - mean).powi(2)).sum();
    let r_squared = 1.0 - residuals.mapv(|r| r * r).sum() / total;
    println!(
        "largest residual: {:.3} mm",
        residuals.mapv(f64::abs).fold(0.0, |a: f64, &b| a.max(b))
    );
    println!("R²: {r_squared:.4}");
    println!("predicted for 2030: {:.1} mm", intercept + slope * 15.0);

    // Many lines at once: one row per point, the same line evaluated for each.
    let points = array![[0.0], [5.0], [10.0]];
    let fitted = points.map_axis(Axis(1), |x| intercept + slope * x[0]);
    println!("at 0, 5 and 10 years: {fitted:.2}");
}
