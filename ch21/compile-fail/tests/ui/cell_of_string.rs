// `Cell::get` copies the value out, so it needs a `Copy` type.
use std::cell::Cell;

fn main() {
    let name = Cell::new(String::from("fog"));
    let copy = name.get();
    println!("{copy}");
}
