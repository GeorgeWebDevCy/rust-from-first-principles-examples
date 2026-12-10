fn main() {
    let mut scores = vec![90, 72, 85];
    let mut bonuses = Vec::new();
    for score in &scores {
        if *score > 80 {
            bonuses.push(*score + 5);
        }
    }
    scores.extend(bonuses);
    println!("{scores:?}");
}
