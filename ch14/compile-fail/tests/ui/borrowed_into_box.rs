use std::fmt::Display;

fn label(text: &str) -> Box<dyn Display> {
    Box::new(text)
}

fn main() {
    println!("{}", label("fog"));
}
