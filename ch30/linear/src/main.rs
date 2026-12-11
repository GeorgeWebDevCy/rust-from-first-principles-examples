//! linfa: a linear regression trained on one part of the data and tested on the
//! rest, with the metrics that say how good it is.
use linfa::prelude::*;
use linfa_linear::LinearRegression;
use ndarray::{Array1, Array2};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// Ferry crossings: wind speed (knots) and wave height (m), and the crossing time in
/// minutes, which grows with both, plus some variation nothing here explains.
fn crossings(rng: &mut StdRng, n: usize) -> Dataset<f64, f64, ndarray::Ix1> {
    let mut features = Array2::zeros((n, 2));
    let mut minutes = Array1::zeros(n);
    for i in 0..n {
        let wind: f64 = rng.gen_range(0.0..30.0);
        let waves: f64 = rng.gen_range(0.0..3.0);
        features[[i, 0]] = wind;
        features[[i, 1]] = waves;
        minutes[i] = 20.0 + 0.4 * wind + 3.0 * waves + rng.gen_range(-2.0..2.0);
    }
    Dataset::new(features, minutes).with_feature_names(vec!["wind", "waves"])
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A fixed seed makes every run, and this book's output, the same.
    let mut rng = StdRng::seed_from_u64(29);
    let data = crossings(&mut rng, 200);
    println!(
        "{} crossings, {} features: {:?}",
        data.nsamples(),
        data.nfeatures(),
        data.feature_names()
    );

    // Hold back a fifth of the data, chosen at random, to test the model on.
    let (train, test) = data.shuffle(&mut rng).split_with_ratio(0.8);
    println!(
        "training on {}, testing on {}",
        train.nsamples(),
        test.nsamples()
    );

    let model = LinearRegression::default().fit(&train)?;
    println!(
        "minutes = {:.2} + {:.3} × wind + {:.3} × waves",
        model.intercept(),
        model.params()[0],
        model.params()[1]
    );

    let predicted = model.predict(&test);
    println!(
        "first three predictions: {:.1}",
        predicted.slice(ndarray::s![..3])
    );
    println!(
        "and the real times:      {:.1}",
        test.targets().slice(ndarray::s![..3])
    );
    println!(
        "mean absolute error: {:.2} minutes",
        predicted.mean_absolute_error(&test)?
    );
    println!("R² on the test set: {:.3}", predicted.r2(&test)?);

    // A model can look better on the data it learned from than on new data. When
    // the two scores agree, as they do here, it hasn't just memorised its examples.
    let on_train = model.predict(&train);
    println!("R² on the training set: {:.3}", on_train.r2(&train)?);

    // A new crossing: 25 knots and 2.5 m waves.
    let tomorrow = ndarray::array![[25.0, 2.5]];
    println!(
        "predicted for 25 knots, 2.5 m: {:.1} minutes",
        model.predict(&tomorrow)[0]
    );
    Ok(())
}
