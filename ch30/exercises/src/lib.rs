//! Chapter 30 exercises: worked answers, checked by the tests at the bottom.
use ndarray::{Array2, ArrayView1, Axis};
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;

/// Exercise 1 (★): the share of predictions that match, or `None` if there are
/// none or the lengths differ.
pub fn accuracy<T: PartialEq>(predicted: &[T], actual: &[T]) -> Option<f64> {
    if predicted.is_empty() || predicted.len() != actual.len() {
        return None;
    }
    let correct = predicted.iter().zip(actual).filter(|(p, a)| p == a).count();
    Some(correct as f64 / predicted.len() as f64)
}

/// Exercise 2 (★): the counts of a binary confusion matrix, `true` being positive.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Confusion {
    pub true_positives: usize,
    pub false_positives: usize,
    pub false_negatives: usize,
    pub true_negatives: usize,
}

impl Confusion {
    pub fn new(predicted: &[bool], actual: &[bool]) -> Confusion {
        let mut counts = Confusion::default();
        for (&p, &a) in predicted.iter().zip(actual) {
            match (p, a) {
                (true, true) => counts.true_positives += 1,
                (true, false) => counts.false_positives += 1,
                (false, true) => counts.false_negatives += 1,
                (false, false) => counts.true_negatives += 1,
            }
        }
        counts
    }

    /// Of the cases predicted positive, the share that were. `None` if none were
    /// predicted positive.
    pub fn precision(&self) -> Option<f64> {
        ratio(
            self.true_positives,
            self.true_positives + self.false_positives,
        )
    }

    /// Of the positive cases, the share that were predicted. `None` if there were
    /// none.
    pub fn recall(&self) -> Option<f64> {
        ratio(
            self.true_positives,
            self.true_positives + self.false_negatives,
        )
    }

    /// The harmonic mean of precision and recall.
    pub fn f1(&self) -> Option<f64> {
        let (p, r) = (self.precision()?, self.recall()?);
        (p + r > 0.0).then(|| 2.0 * p * r / (p + r))
    }
}

fn ratio(part: usize, whole: usize) -> Option<f64> {
    (whole > 0).then(|| part as f64 / whole as f64)
}

/// Exercise 3 (★★): shuffles `items` with a seeded generator and splits off the
/// last `test_share` of them (rounded) as the test set.
pub fn train_test_split<T: Clone>(items: &[T], test_share: f64, seed: u64) -> (Vec<T>, Vec<T>) {
    assert!(
        (0.0..=1.0).contains(&test_share),
        "test_share must be 0 to 1"
    );
    let mut shuffled = items.to_vec();
    shuffled.shuffle(&mut StdRng::seed_from_u64(seed));
    let test_len = (items.len() as f64 * test_share).round() as usize;
    let test = shuffled.split_off(items.len() - test_len);
    (shuffled, test)
}

/// Exercise 4 (★★): `k` folds for cross-validation of `n` items: in each, a run of
/// indices to test on and the rest to train on. Fold sizes differ by at most one.
pub fn k_folds(n: usize, k: usize) -> Vec<(Vec<usize>, Vec<usize>)> {
    assert!(k > 0 && k <= n, "need 1 to n folds");
    let mut folds = Vec::with_capacity(k);
    let mut start = 0;
    for fold in 0..k {
        // The first n % k folds take one extra item.
        let len = n / k + usize::from(fold < n % k);
        let test: Vec<usize> = (start..start + len).collect();
        let train: Vec<usize> = (0..start).chain(start + len..n).collect();
        folds.push((train, test));
        start += len;
    }
    folds
}

/// Exercise 5 (★★): the line `y = a + b·x` fitted by gradient descent on the mean
/// squared error, from a = b = 0.
pub fn fit_line_descent(xs: &[f64], ys: &[f64], rate: f64, steps: usize) -> (f64, f64) {
    let n = xs.len() as f64;
    let (mut a, mut b) = (0.0, 0.0);
    for _ in 0..steps {
        // The gradient of mean((a + b·x − y)²) with respect to a and to b.
        let (mut da, mut db) = (0.0, 0.0);
        for (&x, &y) in xs.iter().zip(ys) {
            let error = a + b * x - y;
            da += 2.0 * error / n;
            db += 2.0 * error * x / n;
        }
        a -= rate * da;
        b -= rate * db;
    }
    (a, b)
}

/// Exercise 6 (★★★): k-means (Lloyd's algorithm) from the given starting centroids,
/// for at most `iterations` rounds. Returns the centroids and each point's cluster.
/// A centroid that loses all its points stays where it was.
pub fn k_means(
    points: &Array2<f64>,
    mut centroids: Array2<f64>,
    iterations: usize,
) -> (Array2<f64>, Vec<usize>) {
    let mut assigned = vec![usize::MAX; points.nrows()];
    for _ in 0..iterations {
        // Assign each point to its nearest centroid.
        let next: Vec<usize> = points
            .rows()
            .into_iter()
            .map(|point| nearest(point, &centroids))
            .collect();
        if next == assigned {
            break;
        }
        assigned = next;
        // Move each centroid to the mean of its points.
        for (c, mut centroid) in centroids.rows_mut().into_iter().enumerate() {
            let members: Vec<usize> = (0..assigned.len()).filter(|&i| assigned[i] == c).collect();
            if let Some(mean) = points.select(Axis(0), &members).mean_axis(Axis(0)) {
                centroid.assign(&mean);
            }
        }
    }
    (centroids, assigned)
}

fn nearest(point: ArrayView1<f64>, centroids: &Array2<f64>) -> usize {
    let distance = |c: ArrayView1<f64>| (&point - &c).mapv(|d| d * d).sum();
    (0..centroids.nrows())
        .min_by(|&a, &b| distance(centroids.row(a)).total_cmp(&distance(centroids.row(b))))
        .expect("at least one centroid")
}

#[cfg(test)]
mod tests {
    use ndarray::array;

    use super::*;

    #[test]
    fn exercise_1_accuracy() {
        assert_eq!(accuracy(&[1, 2, 3, 4], &[1, 2, 0, 4]), Some(0.75));
        assert_eq!(accuracy::<u8>(&[], &[]), None);
        assert_eq!(accuracy(&[true], &[true, false]), None);
    }

    #[test]
    fn exercise_2_confusion() {
        let predicted = [true, true, true, false, false, false];
        let actual = [true, true, false, true, false, false];
        let counts = Confusion::new(&predicted, &actual);
        assert_eq!(
            counts,
            Confusion {
                true_positives: 2,
                false_positives: 1,
                false_negatives: 1,
                true_negatives: 2
            }
        );
        assert_eq!(counts.precision(), Some(2.0 / 3.0));
        assert_eq!(counts.recall(), Some(2.0 / 3.0));
        assert!((counts.f1().unwrap() - 2.0 / 3.0).abs() < 1e-12);
        let never = Confusion::new(&[false, false], &[true, false]);
        assert_eq!(never.precision(), None);
        assert_eq!(never.recall(), Some(0.0));
        assert_eq!(never.f1(), None);
    }

    #[test]
    fn exercise_3_split() {
        let items: Vec<u32> = (0..10).collect();
        let (train, test) = train_test_split(&items, 0.3, 7);
        assert_eq!((train.len(), test.len()), (7, 3));
        let mut all: Vec<u32> = train.iter().chain(&test).copied().collect();
        all.sort();
        assert_eq!(all, items);
        // The same seed gives the same split; the split isn't just the end.
        assert_eq!(train_test_split(&items, 0.3, 7), (train, test.clone()));
        assert_ne!(test, [7, 8, 9]);
    }

    #[test]
    fn exercise_4_folds() {
        let folds = k_folds(10, 3);
        let sizes: Vec<usize> = folds.iter().map(|(_, test)| test.len()).collect();
        assert_eq!(sizes, [4, 3, 3]);
        assert_eq!(folds[1].1, [4, 5, 6]);
        assert_eq!(folds[1].0, [0, 1, 2, 3, 7, 8, 9]);
        // Every index is tested exactly once.
        let mut tested: Vec<usize> = folds.into_iter().flat_map(|(_, test)| test).collect();
        tested.sort();
        assert_eq!(tested, (0..10).collect::<Vec<_>>());
    }

    #[test]
    fn exercise_5_descent_finds_the_line() {
        let xs = [0.0, 1.0, 2.0, 3.0, 4.0];
        let ys: Vec<f64> = xs.iter().map(|x| 1.5 + 2.0 * x).collect();
        let (a, b) = fit_line_descent(&xs, &ys, 0.05, 5_000);
        assert!((a - 1.5).abs() < 1e-6, "{a}");
        assert!((b - 2.0).abs() < 1e-6, "{b}");
        // Too large a step overshoots further each time.
        let (a, _) = fit_line_descent(&xs, &ys, 0.5, 50);
        assert!(a.abs() > 1e6 || a.is_nan());
    }

    #[test]
    fn exercise_6_k_means() {
        let points = array![
            [0.0, 0.0],
            [0.0, 1.0],
            [10.0, 10.0],
            [10.0, 11.0],
            [1.0, 0.0]
        ];
        let start = array![[0.0, 0.0], [0.0, 1.0]];
        let (centroids, assigned) = k_means(&points, start, 100);
        assert_eq!(assigned, [0, 0, 1, 1, 0]);
        let expected = array![[1.0 / 3.0, 1.0 / 3.0], [10.0, 10.5]];
        assert!((centroids - expected).mapv(f64::abs).sum() < 1e-12);
    }
}
