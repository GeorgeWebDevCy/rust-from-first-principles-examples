use std::env;

fn main() {
    let first = env::args().nth(1).unwrap_or(String::from("world"));
    let second = env::args().nth(2).unwrap_or_default();
    let name = format!("{first} {second}");
    println!("Hello, {}!", name.trim());
}
