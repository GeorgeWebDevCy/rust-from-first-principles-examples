//! Chapter 29 exercises: worked answers, checked by the tests at the bottom.
use ndarray::{Array1, Array2, Axis};

/// Exercise 1 (★): each column's mean and sample standard deviation, or `None` for
/// fewer than two rows.
pub fn column_stats(data: &Array2<f64>) -> Option<(Array1<f64>, Array1<f64>)> {
    if data.nrows() < 2 {
        return None;
    }
    let mean = data.mean_axis(Axis(0))?;
    // `ddof` 1 divides by n − 1: the sample standard deviation.
    let std = data.std_axis(Axis(0), 1.0);
    Some((mean, std))
}

/// Exercise 2 (★): each value as the number of standard deviations from its column's
/// mean. A column whose values are all the same becomes zeros.
pub fn standardise(data: &Array2<f64>) -> Option<Array2<f64>> {
    let (mean, std) = column_stats(data)?;
    // Dividing by 1 instead of 0 turns a constant column's zero differences to zero.
    let std = std.mapv(|s| if s == 0.0 { 1.0 } else { s });
    Some((data - &mean) / &std)
}

/// Exercise 3 (★★): a running mean and variance, by Welford's method.
#[derive(Debug, Default, Clone, Copy)]
pub struct Running {
    count: u64,
    mean: f64,
    squares: f64,
}

impl Running {
    pub fn push(&mut self, value: f64) {
        self.count += 1;
        let delta = value - self.mean;
        self.mean += delta / self.count as f64;
        self.squares += delta * (value - self.mean);
    }

    pub fn count(&self) -> u64 {
        self.count
    }

    pub fn mean(&self) -> Option<f64> {
        (self.count > 0).then_some(self.mean)
    }

    /// The sample variance, which needs at least two values.
    pub fn variance(&self) -> Option<f64> {
        (self.count > 1).then(|| self.squares / (self.count - 1) as f64)
    }
}

impl FromIterator<f64> for Running {
    fn from_iter<I: IntoIterator<Item = f64>>(values: I) -> Running {
        let mut running = Running::default();
        for value in values {
            running.push(value);
        }
        running
    }
}

/// Exercise 4 (★★): the mean of each run of `window` neighbouring values. Empty if
/// `window` is 0 or longer than the data.
pub fn moving_average(values: &Array1<f64>, window: usize) -> Array1<f64> {
    if window == 0 || window > values.len() {
        return Array1::zeros(0);
    }
    values
        .windows(window)
        .into_iter()
        .map(|run| run.sum() / window as f64)
        .collect()
}

/// Exercise 5 (★★): the cosine similarity of every pair of rows, as a square matrix.
/// A row of zeros is similar to nothing, itself included.
pub fn cosine_matrix(rows: &Array2<f64>) -> Array2<f64> {
    let norms = rows.map_axis(Axis(1), |row| row.dot(&row).sqrt());
    let mut unit = rows.clone();
    for (mut row, &norm) in unit.rows_mut().into_iter().zip(&norms) {
        if norm > 0.0 {
            row /= norm;
        }
    }
    // Row i of `unit` dotted with row j is entry (i, j) of `unit · unitᵀ`.
    unit.dot(&unit.t())
}

/// Exercise 6 (★★★): the largest eigenvalue (by size) of a square matrix and its unit
/// eigenvector, by power iteration, or `None` if it doesn't settle within
/// `iterations` steps.
pub fn largest_eigen(matrix: &Array2<f64>, iterations: usize) -> Option<(f64, Array1<f64>)> {
    let n = matrix.nrows();
    assert_eq!(matrix.ncols(), n, "the matrix must be square");
    // A start that isn't special in any direction.
    let mut vector: Array1<f64> = (1..=n).map(|i| 1.0 / i as f64).collect();
    vector /= vector.dot(&vector).sqrt();
    for _ in 0..iterations {
        let next = matrix.dot(&vector);
        let norm = next.dot(&next).sqrt();
        if norm == 0.0 {
            return Some((0.0, vector));
        }
        let next = next / norm;
        // Stop when the vector stops moving. For a negative eigenvalue it flips sign
        // at every step, so compare with both signs.
        let moved = |sign: f64| {
            (&next - &(&vector * sign))
                .iter()
                .fold(0.0f64, |a, b| a.max(b.abs()))
        };
        if moved(1.0).min(moved(-1.0)) <= 1e-12 {
            // The Rayleigh quotient gives the eigenvalue, with its sign.
            let value = next.dot(&matrix.dot(&next));
            return Some((value, next));
        }
        vector = next;
    }
    None
}

#[cfg(test)]
mod tests {
    use ndarray::array;

    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn exercise_1_column_stats() {
        let data = array![[1.0, 10.0], [2.0, 10.0], [3.0, 10.0]];
        let (mean, std) = column_stats(&data).unwrap();
        assert_eq!(mean, array![2.0, 10.0]);
        assert_eq!(std, array![1.0, 0.0]);
        assert!(column_stats(&array![[1.0, 2.0]]).is_none());
    }

    #[test]
    fn exercise_2_standardise() {
        let data = array![[1.0, 5.0], [2.0, 5.0], [3.0, 5.0]];
        let z = standardise(&data).unwrap();
        assert_eq!(z, array![[-1.0, 0.0], [0.0, 0.0], [1.0, 0.0]]);
    }

    #[test]
    fn exercise_3_running_matches_two_passes() {
        let values = [4.0, 7.0, 13.0, 16.0].map(|x| x + 1e9);
        let running: Running = values.iter().copied().collect();
        assert_eq!(running.count(), 4);
        assert!(close(running.mean().unwrap(), 1e9 + 10.0));
        assert!(close(running.variance().unwrap(), 30.0));
        assert_eq!(Running::default().mean(), None);
        assert_eq!([1.0].into_iter().collect::<Running>().variance(), None);
    }

    #[test]
    fn exercise_4_moving_average() {
        let values = array![1.0, 2.0, 3.0, 4.0, 5.0];
        assert_eq!(moving_average(&values, 2), array![1.5, 2.5, 3.5, 4.5]);
        assert_eq!(moving_average(&values, 5), array![3.0]);
        assert_eq!(moving_average(&values, 6).len(), 0);
        assert_eq!(moving_average(&values, 0).len(), 0);
    }

    #[test]
    fn exercise_5_cosine_matrix() {
        let rows = array![[1.0, 0.0], [1.0, 1.0], [0.0, 0.0], [0.0, 3.0]];
        let similarity = cosine_matrix(&rows);
        assert_eq!(similarity.shape(), [4, 4]);
        assert!(close(similarity[[0, 0]], 1.0));
        assert!(close(similarity[[0, 1]], 1.0 / 2f64.sqrt()));
        assert!(close(similarity[[1, 0]], similarity[[0, 1]]));
        assert_eq!(similarity[[2, 2]], 0.0);
        assert!(close(similarity[[0, 3]], 0.0));
    }

    #[test]
    fn exercise_6_power_iteration() {
        // Eigenvalues 3 and 1; the eigenvector for 3 is (1, 1) / √2.
        let matrix = array![[2.0, 1.0], [1.0, 2.0]];
        let (value, vector) = largest_eigen(&matrix, 1000).unwrap();
        assert!(close(value, 3.0));
        assert!(close(vector[0].abs(), 1.0 / 2f64.sqrt()));
        assert!(close(vector[0], vector[1]));
        // A negative eigenvalue: the vector flips sign at every step.
        let negative = array![[-4.0, 0.0], [0.0, 1.0]];
        let (value, vector) = largest_eigen(&negative, 1000).unwrap();
        assert!(close(value, -4.0));
        assert!(close(vector[0].abs(), 1.0));
        let zero = Array2::zeros((2, 2));
        assert_eq!(largest_eigen(&zero, 10).unwrap().0, 0.0);
    }
}
