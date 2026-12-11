// An `Rc`'s count isn't updated atomically, so an `Rc` can't move to another thread.
use std::rc::Rc;
use std::thread;

fn main() {
    let shared = Rc::new(String::from("fog"));
    let handle = thread::spawn(move || println!("{shared}"));
    handle.join().unwrap();
}
