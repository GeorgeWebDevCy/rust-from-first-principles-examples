use std::env;

fn main() {
    let start: u8 = env::args()
        .nth(1)
        .expect("usage: overflow <number>")
        .parse()
        .expect("a number from 0 to 255");
    let total = start + 10;
    println!("{start} + 10 = {total}");
}
