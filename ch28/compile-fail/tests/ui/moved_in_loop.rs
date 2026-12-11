// The function takes the vector by value, so the first call uses it up.
fn total_length(words: Vec<String>) -> usize {
    words.iter().map(String::len).sum()
}

fn main() {
    let words = vec![String::from("fog"), String::from("harbour")];
    for _ in 0..3 {
        println!("{}", total_length(words));
    }
}
