fn is_passing(score: u32) -> bool {
    score >= 50
}

fn main() {
    let scores = [90, 42, 67];
    for score in scores {
        println!("{score} passed: {}", is_passing(score));
    }
}
