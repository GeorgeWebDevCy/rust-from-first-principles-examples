//! Dyn compatibility: which traits can be used as trait objects, and how to fix one that can't.
use std::fmt::Display;

/// A trait with a generic method can't be a trait object as it stands, because a
/// vtable can't hold a copy of `log` for every possible `T`. Marking the method
/// `where Self: Sized` leaves it out of trait objects, and the rest of the trait works.
trait Logger {
    fn write(&mut self, line: &str);

    fn log<T: Display>(&mut self, value: T)
    where
        Self: Sized,
    {
        self.write(&value.to_string());
    }

    /// Methods that return `Self` need the same treatment.
    fn fresh() -> Self
    where
        Self: Sized;
}

#[derive(Default)]
struct Memory {
    lines: Vec<String>,
}

impl Logger for Memory {
    fn write(&mut self, line: &str) {
        self.lines.push(line.to_string());
    }

    fn fresh() -> Self {
        Memory::default()
    }
}

struct Shouting {
    lines: Vec<String>,
}

impl Logger for Shouting {
    fn write(&mut self, line: &str) {
        self.lines.push(line.to_uppercase());
    }

    fn fresh() -> Self {
        Shouting { lines: Vec::new() }
    }
}

/// Works with any logger, chosen at run time.
fn record(logger: &mut dyn Logger, events: &[&str]) {
    for event in events {
        logger.write(event);
    }
}

fn main() {
    let mut memory = Memory::fresh();
    // On a concrete type, the generic method is still available.
    memory.log(42);
    memory.log('λ');

    let mut shouting = Shouting::fresh();
    let loggers: [&mut dyn Logger; 2] = [&mut memory, &mut shouting];
    for logger in loggers {
        record(logger, &["fog lifts", "ships out"]);
    }

    println!("memory:   {:?}", memory.lines);
    println!("shouting: {:?}", shouting.lines);
}
