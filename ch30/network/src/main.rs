//! Burn: a small neural network learns a boundary that no straight line can draw,
//! then is saved to a file and loaded again.
use burn::nn::loss::BinaryCrossEntropyLossConfig;
use burn::nn::{Linear, LinearConfig, Relu};
use burn::optim::{AdamConfig, GradientsParams};
use burn::prelude::*;
use burn::tensor::activation::sigmoid;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// Two inputs, a hidden layer of 16 units with ReLU, and one output: the logit,
/// whose sigmoid is the probability of the positive class.
#[derive(Module, Debug)]
struct Net {
    hidden: Linear,
    activation: Relu,
    output: Linear,
}

impl Net {
    fn new(device: &Device) -> Self {
        Net {
            hidden: LinearConfig::new(2, 16).init(device),
            activation: Relu::new(),
            output: LinearConfig::new(16, 1).init(device),
        }
    }

    /// `[n, 2]` points in, `[n]` logits out.
    fn forward(&self, points: Tensor<2>) -> Tensor<1> {
        let hidden = self.activation.forward(self.hidden.forward(points));
        self.output.forward(hidden).flatten(0, 1)
    }
}

/// Points in a square, labelled 1 inside a circle of radius 0.6 and 0 outside.
fn circle(rng: &mut StdRng, n: usize) -> (Vec<[f32; 2]>, Vec<i64>) {
    let mut points = Vec::with_capacity(n);
    let mut labels = Vec::with_capacity(n);
    for _ in 0..n {
        let point = [rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0f32)];
        labels.push(i64::from(point[0].powi(2) + point[1].powi(2) < 0.36));
        points.push(point);
    }
    (points, labels)
}

/// Converts points and labels into tensors on `device`.
fn tensors(points: &[[f32; 2]], labels: &[i64], device: &Device) -> (Tensor<2>, Tensor<1, Int>) {
    let flat: Vec<f32> = points.iter().flatten().copied().collect();
    let x = Tensor::<1>::from_data(flat.as_slice(), device).reshape([points.len(), 2]);
    let y = Tensor::<1, Int>::from_data(labels, device);
    (x, y)
}

/// The share of points whose predicted class matches the label.
fn accuracy(model: &Net, x: Tensor<2>, y: Tensor<1, Int>) -> f32 {
    let predicted = sigmoid(model.forward(x)).greater_elem(0.5).int();
    let correct: i64 = predicted.equal(y.clone()).int().sum().into_scalar();
    correct as f32 / y.dims()[0] as f32
}

fn main() {
    let mut rng = StdRng::seed_from_u64(30);
    let (train_points, train_labels) = circle(&mut rng, 800);
    let (test_points, test_labels) = circle(&mut rng, 200);

    // Training needs gradients, so it runs on an autodiff device.
    let device = Device::flex().autodiff();
    device.seed(30);
    let (x, y) = tensors(&train_points, &train_labels, &device);
    let mut model = Net::new(&device);
    let mut optimizer = AdamConfig::new().init();
    let loss_fn = BinaryCrossEntropyLossConfig::new()
        .with_logits(true)
        .init(&device);

    for epoch in 1..=300 {
        let loss = loss_fn.forward(model.forward(x.clone()), y.clone());
        if epoch == 1 || epoch % 50 == 0 {
            let value: f32 = loss.clone().into_scalar();
            println!("epoch {epoch:>3}: loss {value:.4}");
        }
        let grads = GradientsParams::from_grads(loss.backward(), &model);
        model = optimizer.step(0.02, model, grads);
    }

    // For predictions, a copy without autodiff, on a plain device.
    let plain = Device::flex();
    let trained = model.valid();
    let (train_x, train_y) = tensors(&train_points, &train_labels, &plain);
    let (test_x, test_y) = tensors(&test_points, &test_labels, &plain);
    println!(
        "accuracy: {:.3} on training data, {:.3} on test data",
        accuracy(&trained, train_x, train_y),
        accuracy(&trained, test_x.clone(), test_y.clone())
    );

    // Save the weights, then load them into a freshly made network. The file is
    // read as the weights are needed, so it's deleted only at the end.
    let path = std::env::temp_dir().join("ch30-circle.bpk");
    trained.clone().save_file(&path).unwrap();
    let loaded = Net::new(&plain).load_file(&path);
    println!(
        "loaded from a file: accuracy {:.3}",
        accuracy(&loaded, test_x, test_y)
    );

    let probe = Tensor::<2>::from_data([[0.0, 0.0], [0.5, 0.5], [0.9, -0.9]], &plain);
    let chances = sigmoid(loaded.forward(probe));
    println!(
        "inside the circle at (0, 0), (0.5, 0.5), (0.9, -0.9): {:.3?}",
        chances.into_data().try_to_vec::<f32>().unwrap()
    );
    drop(loaded);
    std::fs::remove_file(&path).unwrap();
}
