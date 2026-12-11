// A spawned thread may outlive the function, so it can't borrow the function's locals.
use std::thread;

fn main() {
    let words = vec!["fog", "ships"];
    let handle = thread::spawn(|| println!("{words:?}"));
    handle.join().unwrap();
}
