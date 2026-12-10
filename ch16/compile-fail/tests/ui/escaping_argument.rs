// `FnMut(&str)` means "for any lifetime": the word is only borrowed for the call,
// so the closure can't keep it.
fn for_each_word<F: FnMut(&str)>(text: &str, mut f: F) {
    for word in text.split_whitespace() {
        f(word);
    }
}

fn main() {
    let mut longest = "";
    for_each_word("fog over the harbour", |word| {
        if word.len() > longest.len() {
            longest = word;
        }
    });
    println!("{longest}");
}
