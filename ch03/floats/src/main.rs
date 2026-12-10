fn main() {
    let sum: f64 = 0.1 + 0.2;
    println!("0.1 + 0.2 = {sum}");
    println!("exactly 0.3? {}", sum == 0.3);
    println!("close to 0.3? {}", (sum - 0.3).abs() < 1e-9);

    println!("f32: {}", 1.0_f32 / 3.0);
    println!("f64: {}", 1.0_f64 / 3.0);

    println!("1.0 / 0.0 = {}", 1.0 / 0.0);
    let missing = f64::NAN;
    let copy = missing;
    println!("NaN equals itself? {}", missing == copy);
    println!("is_nan? {}", missing.is_nan());

    let mut readings = vec![2.5, -1.0, 7.25, 0.0];
    readings.sort_by(|a: &f64, b: &f64| a.total_cmp(b));
    println!("{readings:?}");
}
