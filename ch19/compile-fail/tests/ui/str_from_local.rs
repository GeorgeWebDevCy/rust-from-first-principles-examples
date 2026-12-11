// A `&str` can't outlive the `String` it borrows from.
fn shout(word: &str) -> &str {
    let loud = word.to_uppercase();
    &loud
}

fn main() {
    println!("{}", shout("fog"));
}
