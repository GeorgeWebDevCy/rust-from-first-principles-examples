// A `Weak` might outlive its value, so it must be upgraded before use.
use std::rc::{Rc, Weak};

struct Folder {
    name: String,
}

fn main() {
    let folder = Rc::new(Folder {
        name: String::from("books"),
    });
    let parent: Weak<Folder> = Rc::downgrade(&folder);
    println!("{}", parent.name);
}
