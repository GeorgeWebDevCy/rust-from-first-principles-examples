//! Storing closures: callbacks that borrow, and a cache that owns its function.
use std::collections::HashMap;

/// A boxed closure that may borrow anything that lives at least as long as `'a`.
type Handler<'a> = Box<dyn FnMut(&str) + 'a>;

/// A button that calls every handler when it's clicked.
struct Button<'a> {
    label: String,
    handlers: Vec<Handler<'a>>,
}

impl<'a> Button<'a> {
    fn new(label: &str) -> Button<'a> {
        Button {
            label: label.to_string(),
            handlers: Vec::new(),
        }
    }

    fn on_click(&mut self, handler: impl FnMut(&str) + 'a) {
        self.handlers.push(Box::new(handler));
    }

    fn click(&mut self) {
        for handler in &mut self.handlers {
            handler(&self.label);
        }
    }
}

/// Remembers the results of a slow function, which it owns as a generic field.
struct Cache<F: Fn(u64) -> u64> {
    compute: F,
    results: HashMap<u64, u64>,
    misses: u32,
}

impl<F: Fn(u64) -> u64> Cache<F> {
    fn new(compute: F) -> Cache<F> {
        Cache {
            compute,
            results: HashMap::new(),
            misses: 0,
        }
    }

    fn get(&mut self, n: u64) -> u64 {
        if let Some(&value) = self.results.get(&n) {
            return value;
        }
        self.misses += 1;
        let value = (self.compute)(n); // call the field, not a method named `compute`
        self.results.insert(n, value);
        value
    }
}

/// The number of steps the Collatz sequence takes to reach 1 from `n`.
fn collatz_steps(mut n: u64) -> u64 {
    let mut steps = 0;
    while n != 1 {
        n = if n.is_multiple_of(2) {
            n / 2
        } else {
            3 * n + 1
        };
        steps += 1;
    }
    steps
}

fn main() {
    let mut log = Vec::new();
    let mut clicks = 0;
    {
        let mut button = Button::new("Search");
        button.on_click(|label| log.push(format!("{label} clicked")));
        button.on_click(|_| clicks += 1);
        button.click();
        button.click();
    } // `button` is dropped here, and with it the closures' borrows.
    println!("{log:?}, clicks = {clicks}");

    let mut steps = Cache::new(collatz_steps);
    let mut offset_steps = Cache::new(move |n| collatz_steps(n) + clicks);
    for n in [27, 97, 27, 27] {
        println!(
            "steps({n}) = {}, plus clicks = {}",
            steps.get(n),
            offset_steps.get(n)
        );
    }
    println!("computed {} times for 4 lookups", steps.misses);
}
