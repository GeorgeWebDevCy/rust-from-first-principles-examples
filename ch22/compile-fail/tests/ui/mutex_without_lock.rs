// A `Mutex` gives access to its value only through `lock`.
use std::sync::Mutex;

fn main() {
    let numbers = Mutex::new(vec![1, 2, 3]);
    numbers.push(4);
    println!("{numbers:?}");
}
