fn main() {
    let mut scores = vec![90, 72, 85];
    for score in &scores {
        if *score > 80 {
            scores.push(*score + 5);
        }
    }
    println!("{scores:?}");
}
