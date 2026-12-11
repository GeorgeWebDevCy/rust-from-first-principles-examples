//! linfa: logistic regression predicts a category, and a confusion matrix shows
//! which mistakes it makes.
use linfa::prelude::*;
use linfa_logistic::LogisticRegression;
use ndarray::{Array1, Array2, array};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// Days at the harbour: air pressure (hPa) and wind (knots), and whether the
/// ferry was cancelled (`true`). Low pressure and strong wind make it likely.
fn days(rng: &mut StdRng, n: usize) -> Dataset<f64, bool, ndarray::Ix1> {
    let mut features = Array2::zeros((n, 2));
    let mut cancelled = Array1::from_elem(n, false);
    for i in 0..n {
        let pressure: f64 = rng.gen_range(970.0..1040.0);
        let wind: f64 = rng.gen_range(0.0..45.0);
        features[[i, 0]] = pressure;
        features[[i, 1]] = wind;
        // The rule plus noise: some rough days run, some calm ones don't.
        let risk = (1010.0 - pressure) / 10.0 + (wind - 25.0) / 5.0 + rng.gen_range(-4.0..4.0);
        cancelled[i] = risk > 0.0;
    }
    Dataset::new(features, cancelled)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut rng = StdRng::seed_from_u64(31);
    let (train, test) = days(&mut rng, 400).split_with_ratio(0.75);
    let cancelled = train.targets().iter().filter(|&&t| t).count();
    println!(
        "training on {} days, {cancelled} of them cancelled",
        train.nsamples()
    );

    let model = LogisticRegression::default()
        .max_iterations(200)
        .fit(&train)?;
    let predicted = model.predict(&test);

    // As printed, rows are the real outcomes and columns the predictions.
    let matrix = predicted.confusion_matrix(&test)?;
    println!("{matrix:?}");
    println!("accuracy: {:.3}", matrix.accuracy());

    // Counted by hand, with "cancelled" as the positive class.
    let pairs = || predicted.iter().zip(test.targets());
    let hits = pairs().filter(|&(&p, &t)| p && t).count() as f64;
    let false_alarms = pairs().filter(|&(&p, &t)| p && !t).count() as f64;
    let missed = pairs().filter(|&(&p, &t)| !p && t).count() as f64;
    let precision = hits / (hits + false_alarms);
    let recall = hits / (hits + missed);
    println!("precision: {precision:.3} (of the days predicted cancelled, how many were)");
    println!("recall:    {recall:.3} (of the days cancelled, how many were predicted)");
    println!(
        "F1 score:  {:.3}",
        2.0 * precision * recall / (precision + recall)
    );
    // linfa computes the same, treating the first label (`true`) as positive.
    assert_eq!(matrix.precision(), precision as f32);

    // Probabilities, not just labels: how sure the model is that the ferry is
    // cancelled, the larger of the two labels (`true`).
    let tomorrow = array![[985.0, 35.0], [1012.0, 24.0], [1030.0, 8.0]];
    let chances = model.predict_probabilities(&tomorrow);
    let labels = model.predict(&tomorrow);
    for ((day, chance), label) in tomorrow.rows().into_iter().zip(&chances).zip(&labels) {
        println!("{day}: cancelled {label}, probability {chance:.3}");
    }
    Ok(())
}
