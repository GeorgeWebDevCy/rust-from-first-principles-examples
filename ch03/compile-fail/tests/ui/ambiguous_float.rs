fn main() {
    let sum = 0.1 + 0.2;
    println!("{}", (sum - 0.3).abs() < 1e-9);
}
