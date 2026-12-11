//! Interior mutability: changing a value through a shared reference.
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// Counts how often it's asked, even though asking takes `&self`.
struct Lookup {
    words: Vec<&'static str>,
    asked: Cell<u32>,
    cache: RefCell<HashMap<char, usize>>,
}

impl Lookup {
    /// How many words start with `letter`. Answers are remembered.
    fn starting_with(&self, letter: char) -> usize {
        self.asked.set(self.asked.get() + 1);
        if let Some(&count) = self.cache.borrow().get(&letter) {
            return count;
        }
        let count = self.words.iter().filter(|w| w.starts_with(letter)).count();
        self.cache.borrow_mut().insert(letter, count);
        count
    }
}

fn main() {
    let lookup = Lookup {
        words: vec!["fog", "ferry", "ships", "fish"],
        asked: Cell::new(0),
        cache: RefCell::new(HashMap::new()),
    };
    for letter in ['f', 's', 'f'] {
        println!("{letter}: {}", lookup.starting_with(letter));
    }
    println!(
        "asked {} times, {} cached",
        lookup.asked.get(),
        lookup.cache.borrow().len()
    );

    // RefCell checks the borrowing rules at run time.
    let cell = RefCell::new(vec![1, 2, 3]);
    let reading = cell.borrow();
    println!(
        "try_borrow_mut while reading: {:?}",
        cell.try_borrow_mut().is_err()
    );
    drop(reading);
    cell.borrow_mut().push(4);
    println!("after the reader is gone: {:?}", cell.borrow());

    // Rc<RefCell<T>>: shared ownership and shared mutation, together.
    let log = Rc::new(RefCell::new(Vec::new()));
    let loggers: Vec<Rc<RefCell<Vec<String>>>> = (0..2).map(|_| Rc::clone(&log)).collect();
    for (i, logger) in loggers.iter().enumerate() {
        logger.borrow_mut().push(format!("message from logger {i}"));
    }
    println!("{:?}", log.borrow());

    // OnceCell: set once, then read.
    let title: OnceCell<String> = OnceCell::new();
    for attempt in ["The Lighthouse", "Another"] {
        let kept = title.get_or_init(|| String::from(attempt));
        println!("title: {kept}");
    }
}
