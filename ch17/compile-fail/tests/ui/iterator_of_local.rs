// The returned iterator would borrow `words`, a local that's dropped on return.
fn long_words(text: &str) -> impl Iterator<Item = &str> {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.iter().filter(|w| w.len() > 3).copied()
}

fn main() {
    for word in long_words("fog over the harbour") {
        println!("{word}");
    }
}
