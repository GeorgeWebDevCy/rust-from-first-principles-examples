// `collect` can build many kinds of collection; the compiler needs to know which.
fn main() {
    let words = ["fog", "over", "harbour"];
    let lengths = words.iter().map(|w| w.len()).collect();
    println!("{lengths:?}");
}
