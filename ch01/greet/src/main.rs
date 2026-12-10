use std::env;

fn main() {
    // The first argument (index 0) is the program itself; index 1 is the first word you typed.
    let name = env::args().nth(1).unwrap_or(String::from("world"));
    println!("Hello, {name}!");
}
