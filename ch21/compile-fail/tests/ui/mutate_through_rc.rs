// An `Rc` gives shared access only, so the value inside can't be changed.
use std::rc::Rc;

fn main() {
    let shared = Rc::new(vec![1, 2, 3]);
    let other = Rc::clone(&shared);
    shared.push(4);
    println!("{other:?}");
}
