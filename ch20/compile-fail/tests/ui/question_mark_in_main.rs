// `?` returns the error from the function, so the function must return a `Result`.
use std::fs;

fn main() {
    let text = fs::read_to_string("notes.txt")?;
    println!("{text}");
}
