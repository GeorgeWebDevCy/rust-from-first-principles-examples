// `fit` is a method of linfa's `Fit` trait, which must be in scope.
use linfa::Dataset;
use linfa_linear::LinearRegression;
use ndarray::array;

fn main() {
    let data = Dataset::new(array![[1.0], [2.0], [3.0]], array![2.0, 4.0, 6.0]);
    let model = LinearRegression::default().fit(&data).unwrap();
    println!("{}", model.params());
}
