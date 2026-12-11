// `a + &b` consumes `a`, reusing its memory for the result.
use ndarray::array;

fn main() {
    let a = array![1.0, 2.0, 3.0];
    let b = array![10.0, 20.0, 30.0];
    let sum = a + &b;
    println!("{sum} is the sum of {a} and {b}");
}
