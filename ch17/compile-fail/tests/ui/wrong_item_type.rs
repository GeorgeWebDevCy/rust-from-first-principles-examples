// `iter()` on a vector of numbers yields references, not numbers.
fn main() {
    let scores = vec![3, 18, 7];
    let doubled: Vec<i32> = scores.iter().map(|s| s * 2).collect();
    let copies: Vec<i32> = scores.iter().collect();
    println!("{doubled:?} {copies:?}");
}
