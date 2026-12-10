fn add_bonus(scores: &mut [i32]) {
    for score in scores {
        *score += 5;
    }
}

fn main() {
    let scores = vec![70, 85];
    add_bonus(&mut scores);
    println!("{scores:?}");
}
