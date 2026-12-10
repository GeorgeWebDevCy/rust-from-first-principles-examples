//! Chapter 16 exercises: solutions, checked by the tests at the bottom.
use std::collections::HashMap;

// Exercise 1: apply a function n times.

/// `f(f(...f(x)))`, with `f` applied `n` times.
pub fn apply_n<F: Fn(i64) -> i64>(f: F, n: u32, x: i64) -> i64 {
    let mut value = x;
    for _ in 0..n {
        value = f(value);
    }
    value
}

// Exercise 2: composition.

/// A function that applies `f`, then `g`.
pub fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
}

// Exercise 3: a counter with a step.

/// Returns `start`, then `start + step`, then `start + 2 * step`, and so on.
pub fn make_counter(start: i64, step: i64) -> impl FnMut() -> i64 {
    let mut next = start;
    move || {
        let current = next;
        next += step;
        current
    }
}

// Exercise 4: retrying.

/// Calls `operation` with the attempt number, 1, 2, ..., up to `attempts`
/// times, stopping at the first success. On failure, returns every error.
pub fn retry<T, E>(
    attempts: u32,
    mut operation: impl FnMut(u32) -> Result<T, E>,
) -> Result<T, Vec<E>> {
    let mut errors = Vec::new();
    for attempt in 1..=attempts {
        match operation(attempt) {
            Ok(value) => return Ok(value),
            Err(error) => errors.push(error),
        }
    }
    Err(errors)
}

// Exercise 5: an event dispatcher.

type Handler<'a> = Box<dyn FnMut(&str) + 'a>;

/// Calls the handlers registered for an event, in the order they were added.
#[derive(Default)]
pub struct Dispatcher<'a> {
    handlers: HashMap<String, Vec<Handler<'a>>>,
}

impl<'a> Dispatcher<'a> {
    pub fn new() -> Dispatcher<'a> {
        Dispatcher::default()
    }

    pub fn on(&mut self, event: &str, handler: impl FnMut(&str) + 'a) {
        self.handlers
            .entry(event.to_string())
            .or_default()
            .push(Box::new(handler));
    }

    /// Calls each handler for `event` with `payload`, and returns how many ran.
    pub fn emit(&mut self, event: &str, payload: &str) -> usize {
        let Some(handlers) = self.handlers.get_mut(event) else {
            return 0;
        };
        for handler in handlers.iter_mut() {
            handler(payload);
        }
        handlers.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_n_times() {
        assert_eq!(apply_n(|x| x * 2, 10, 1), 1024);
        assert_eq!(apply_n(|x| x + 3, 0, 5), 5);
        let step = 7;
        assert_eq!(apply_n(|x| x - step, 3, 0), -21);
    }

    #[test]
    fn composes() {
        let times_ten_plus_one = compose(|x: i32| x * 10, |x: i32| x + 1);
        assert_eq!(times_ten_plus_one(4), 41);
        let even_length = compose(str::len, |n: usize| n.is_multiple_of(2));
        assert!(!even_length("fog"));
        assert!(even_length("ships!"));
        let shout = compose(|s: &str| s.to_uppercase(), |s: String| s + "!");
        assert_eq!(shout("ahoy"), "AHOY!");
    }

    #[test]
    fn counters_are_independent() {
        let mut tens = make_counter(0, 10);
        let mut down = make_counter(3, -1);
        assert_eq!([tens(), tens(), tens()], [0, 10, 20]);
        assert_eq!([down(), down(), down(), down()], [3, 2, 1, 0]);
        assert_eq!(tens(), 30);
    }

    #[test]
    fn retries_until_success_or_gives_up() {
        let mut calls = 0;
        let result = retry(5, |attempt| {
            calls += 1;
            if attempt < 3 {
                Err(format!("attempt {attempt} failed"))
            } else {
                Ok(attempt * 100)
            }
        });
        assert_eq!(result, Ok(300));
        assert_eq!(calls, 3);

        let failed: Result<(), Vec<u32>> = retry(2, Err);
        assert_eq!(failed, Err(vec![1, 2]));
        let never: Result<(), Vec<u32>> = retry(0, Err);
        assert_eq!(never, Err(vec![]));
    }

    #[test]
    fn dispatches_to_borrowing_handlers() {
        let mut log = Vec::new();
        let mut saves = 0;
        {
            let mut events = Dispatcher::new();
            events.on("open", |name| log.push(format!("opened {name}")));
            events.on("save", |_| saves += 1);
            events.on("save", |name| println!("saved {name}"));
            assert_eq!(events.emit("open", "notes.md"), 1);
            assert_eq!(events.emit("save", "notes.md"), 2);
            assert_eq!(events.emit("save", "plan.md"), 2);
            assert_eq!(events.emit("close", "plan.md"), 0);
        }
        assert_eq!(log, ["opened notes.md"]);
        assert_eq!(saves, 2);
    }
}
