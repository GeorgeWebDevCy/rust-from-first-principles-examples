// An array has one element type: floats and integers don't mix.
use ndarray::array;

fn main() {
    let heights = array![4.2, 3.9, 5.1];
    let counts = array![3, 2, 4];
    println!("{}", heights * counts);
}
