fn is_passing(score: u32) -> bool {
    let passed = score >= 50;
    if passed == true {
        return true;
    } else {
        return false;
    }
}

fn main() {
    let scores = vec![90, 42, 67];
    for i in 0..scores.len() {
        println!("{} passed: {}", scores[i], is_passing(scores[i]));
    }
}
