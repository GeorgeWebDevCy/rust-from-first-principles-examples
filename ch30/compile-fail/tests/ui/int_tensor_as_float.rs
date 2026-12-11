// Labels are an integer tensor; a sigmoid needs floats.
use burn::prelude::*;
use burn::tensor::activation::sigmoid;

fn main() {
    let device = Device::flex();
    let labels = Tensor::<1, Int>::from_data([0, 1, 1], &device);
    println!("{}", sigmoid(labels));
}
