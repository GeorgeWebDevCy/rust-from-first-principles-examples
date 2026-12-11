// A path needn't be Unicode, so it isn't a `&str`.
use std::path::Path;

fn shout(text: &str) -> String {
    text.to_uppercase()
}

fn main() {
    let path = Path::new("notes.txt");
    println!("{}", shout(path));
}
