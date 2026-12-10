fn main() {
    let scores = vec![90, 72, 85];
    let mut all = scores.clone();
    for score in &scores {
        if *score > 80 {
            all.push(*score + 5);
        }
    }
    println!("{all:?}");
}
