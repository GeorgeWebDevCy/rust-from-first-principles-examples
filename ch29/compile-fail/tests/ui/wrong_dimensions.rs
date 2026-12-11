// The number of dimensions is part of the type.
use ndarray::{Array2, array};

fn main() {
    let grid: Array2<f64> = array![1.0, 2.0, 3.0];
    println!("{grid}");
}
