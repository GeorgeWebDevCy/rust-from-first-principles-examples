fn word_count(text: String) -> usize {
    text.split_whitespace().count()
}

fn main() {
    let text = String::from("the keeper counts the ships");
    let words = word_count(text);
    println!("{words} words in {text:?}");
}
