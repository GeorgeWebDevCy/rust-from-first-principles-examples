// Reading can fail, so the result is a `Result`, not the text.
use std::fs;

fn main() {
    let text: String = fs::read_to_string("notes.txt");
    println!("{text}");
}
