//! ndarray: arrays of any number of dimensions, views, slices, arithmetic with
//! broadcasting, reductions along an axis, and matrix products.
use lumen_like::Vector;
use ndarray::{Array, Array1, Array2, ArrayView1, Axis, Zip, array, s};

/// A stand-in for Lumen's `Vector`: a `Vec<f32>` that can lend out a slice.
mod lumen_like {
    pub struct Vector(pub Vec<f32>);

    impl AsRef<[f32]> for Vector {
        fn as_ref(&self) -> &[f32] {
            &self.0
        }
    }
}

fn making() -> Array2<f64> {
    // High tide in metres: one row per day, one column per station.
    let tides: Array2<f64> = array![
        [4.2, 3.9, 5.1],
        [4.4, 4.0, 5.3],
        [4.1, 3.7, 4.9],
        [4.6, 4.2, 5.6],
    ];
    println!(
        "shape {:?}, {} values, {} dimensions",
        tides.shape(),
        tides.len(),
        tides.ndim()
    );
    println!("day 2, station 3: {}", tides[[1, 2]]);

    let zeros = Array2::<f64>::zeros((2, 3));
    let steps = Array::linspace(0.0, 1.0, 5);
    let grid = Array::from_shape_vec((2, 3), vec![1, 2, 3, 4, 5, 6]).unwrap();
    println!("zeros:\n{zeros}");
    println!("linspace: {steps}");
    println!("from a Vec:\n{grid}");
    tides
}

fn views(tides: &Array2<f64>) {
    // Rows, columns and slices are views: they borrow the array's data.
    let first_day = tides.row(0);
    let station_two = tides.column(1);
    let last_two_days = tides.slice(s![2.., ..]);
    let every_other = tides.slice(s![..;2, 0]);
    println!("first day: {first_day}");
    println!("station 2: {station_two}");
    println!("last two days:\n{last_two_days}");
    println!("every other day at station 1: {every_other}");
    println!("transposed shape: {:?}", tides.t().shape());
}

fn arithmetic(tides: &Array2<f64>) {
    // Whole-array arithmetic: no loops, and no indexes to get wrong.
    let in_feet = tides * 3.281;
    println!("first day in feet: {:.2}", in_feet.row(0));

    // Reductions along an axis: Axis(0) runs down the rows, Axis(1) across them.
    let by_station = tides.mean_axis(Axis(0)).unwrap();
    let by_day = tides.sum_axis(Axis(1));
    println!("mean by station: {by_station:.3}");
    println!("total by day: {by_day:.1}");

    // Broadcasting: a 1-D array is repeated for every row of the 2-D one.
    let differences = tides - &by_station;
    println!("difference from each station's mean:\n{differences:.3}");

    // `Zip` walks several arrays of the same shape together.
    let mut highest = Array1::<f64>::zeros(tides.ncols());
    Zip::from(&mut highest)
        .and(tides.columns())
        .for_each(|best, column| *best = column.fold(f64::MIN, |a, &b| a.max(b)));
    println!("highest by station: {highest}");
}

fn products() {
    let a = array![[1.0, 2.0], [3.0, 4.0]];
    let b = array![[0.0, 1.0], [1.0, 0.0]];
    let v = array![10.0, 20.0];
    println!("a * b, value by value:\n{}", &a * &b);
    println!("a.dot(b), the matrix product:\n{}", a.dot(&b));
    println!("a.dot(v): {}", a.dot(&v));
}

fn vectors() {
    // Any slice can be viewed as an array without copying, so a type that lends out
    // its numbers, as Lumen's `Vector` does, can use ndarray's operations.
    let query = Vector(vec![1.0, 0.0, 2.0]);
    let document = Vector(vec![2.0, 1.0, 2.0]);
    let q = ArrayView1::from(query.as_ref());
    let d = ArrayView1::from(document.as_ref());
    let cosine = q.dot(&d) / (q.dot(&q).sqrt() * d.dot(&d).sqrt());
    println!("cosine similarity: {cosine:.4}");
}

fn main() {
    let tides = making();
    views(&tides);
    arithmetic(&tides);
    products();
    vectors();
}
