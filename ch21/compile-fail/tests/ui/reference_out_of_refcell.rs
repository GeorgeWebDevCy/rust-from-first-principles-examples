// A `RefCell` borrow ends when its guard is dropped, so a plain reference can't escape.
use std::cell::RefCell;

struct Notes {
    lines: RefCell<Vec<String>>,
}

impl Notes {
    fn first(&self) -> &String {
        &self.lines.borrow()[0]
    }
}

fn main() {
    let notes = Notes {
        lines: RefCell::new(vec![String::from("fog")]),
    };
    println!("{}", notes.first());
}
