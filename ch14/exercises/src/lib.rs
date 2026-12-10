//! Chapter 14 exercises: solutions, checked by the tests at the bottom.
use std::collections::HashMap;
use std::fmt::Display;

// Exercise 1: a collection of trait objects.

pub trait Notifier {
    fn send(&self, message: &str) -> String;
}

pub struct Email {
    pub address: String,
}

pub struct Sms {
    pub number: String,
}

impl Notifier for Email {
    fn send(&self, message: &str) -> String {
        format!("email to {}: {message}", self.address)
    }
}

impl Notifier for Sms {
    fn send(&self, message: &str) -> String {
        // Text messages are short: keep the first 18 characters.
        let short: String = message.chars().take(18).collect();
        format!("sms to {}: {short}", self.number)
    }
}

pub fn broadcast(notifiers: &[Box<dyn Notifier>], message: &str) -> Vec<String> {
    let mut sent = Vec::new();
    for notifier in notifiers {
        sent.push(notifier.send(message));
    }
    sent
}

// Exercise 2: references to trait objects.

pub fn describe_all(items: &[&dyn Display]) -> String {
    let mut parts = Vec::new();
    for item in items {
        parts.push(item.to_string());
    }
    parts.join(", ")
}

// Exercise 3: making a trait dyn compatible.

pub trait Store {
    fn get(&self, key: &str) -> Option<String>;
    fn put(&mut self, key: &str, value: String);

    /// Generic, so it's left out of trait objects with `where Self: Sized`.
    fn put_value<V: Display>(&mut self, key: &str, value: V)
    where
        Self: Sized,
    {
        self.put(key, value.to_string());
    }
}

#[derive(Default)]
pub struct MemoryStore {
    values: HashMap<String, String>,
}

impl Store for MemoryStore {
    fn get(&self, key: &str) -> Option<String> {
        self.values.get(key).cloned()
    }

    fn put(&mut self, key: &str, value: String) {
        self.values.insert(key.to_string(), value);
    }
}

/// Copies the given keys between any two stores, returning how many existed.
pub fn copy_keys(from: &dyn Store, to: &mut dyn Store, keys: &[&str]) -> usize {
    let mut copied = 0;
    for key in keys {
        if let Some(value) = from.get(key) {
            to.put(key, value);
            copied += 1;
        }
    }
    copied
}

// Exercise 4: returning `impl Iterator`.

struct Fibonacci {
    current: Option<u64>,
    next: Option<u64>,
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let value = self.current?;
        self.current = self.next;
        self.next = match self.next {
            Some(next) => value.checked_add(next),
            None => None,
        };
        Some(value)
    }
}

/// The struct stays private: callers see only "an iterator of `u64`".
pub fn fibonacci() -> impl Iterator<Item = u64> {
    Fibonacci {
        current: Some(0),
        next: Some(1),
    }
}

pub fn odd_numbers_below(limit: u32) -> impl Iterator<Item = u32> {
    (1..limit).step_by(2)
}

// Exercise 5: a registry of commands.

pub trait Command {
    fn name(&self) -> &str;
    fn run(&self, args: &[&str]) -> String;
}

pub struct Echo;
pub struct Add;
pub struct Upper;

impl Command for Echo {
    fn name(&self) -> &str {
        "echo"
    }

    fn run(&self, args: &[&str]) -> String {
        args.join(" ")
    }
}

impl Command for Add {
    fn name(&self) -> &str {
        "add"
    }

    fn run(&self, args: &[&str]) -> String {
        let mut total: i64 = 0;
        for arg in args {
            match arg.parse::<i64>() {
                Ok(n) => total += n,
                Err(_) => return format!("not a number: {arg}"),
            }
        }
        total.to_string()
    }
}

impl Command for Upper {
    fn name(&self) -> &str {
        "upper"
    }

    fn run(&self, args: &[&str]) -> String {
        args.join(" ").to_uppercase()
    }
}

#[derive(Default)]
pub struct Registry {
    commands: Vec<Box<dyn Command>>,
}

impl Registry {
    /// Adds a command, replacing any command with the same name.
    pub fn register(&mut self, command: Box<dyn Command>) {
        let mut i = 0;
        while i < self.commands.len() {
            if self.commands[i].name() == command.name() {
                self.commands.remove(i);
            } else {
                i += 1;
            }
        }
        self.commands.push(command);
    }

    pub fn names(&self) -> Vec<&str> {
        let mut names = Vec::new();
        for command in &self.commands {
            names.push(command.name());
        }
        names
    }

    /// Runs a line such as `add 2 3`.
    pub fn run(&self, line: &str) -> Result<String, String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((name, args)) = words.split_first() else {
            return Err(String::from("empty command"));
        };
        for command in &self.commands {
            if command.name() == *name {
                return Ok(command.run(args));
            }
        }
        Err(format!(
            "unknown command {name:?} (try: {})",
            self.names().join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_1_broadcast() {
        let notifiers: Vec<Box<dyn Notifier>> = vec![
            Box::new(Email {
                address: String::from("ada@example.com"),
            }),
            Box::new(Sms {
                number: String::from("555-0100"),
            }),
        ];
        assert_eq!(
            broadcast(&notifiers, "The fog has lifted over the harbour"),
            [
                "email to ada@example.com: The fog has lifted over the harbour",
                "sms to 555-0100: The fog has lifted"
            ]
        );
    }

    #[test]
    fn exercise_2_describe_all() {
        assert_eq!(describe_all(&[&3, &"fog", &2.5, &'λ']), "3, fog, 2.5, λ");
        assert_eq!(describe_all(&[]), "");
    }

    #[test]
    fn exercise_3_stores() {
        let mut a = MemoryStore::default();
        a.put_value("ships", 3);
        a.put_value("fog", true);
        let mut b = MemoryStore::default();
        assert_eq!(copy_keys(&a, &mut b, &["ships", "gulls", "fog"]), 2);
        assert_eq!(b.get("ships").as_deref(), Some("3"));
        assert_eq!(b.get("gulls"), None);
    }

    #[test]
    fn exercise_4_iterators() {
        let first: Vec<u64> = fibonacci().take(6).collect();
        assert_eq!(first, [0, 1, 1, 2, 3, 5]);
        assert_eq!(fibonacci().count(), 94);
        let odd: Vec<u32> = odd_numbers_below(10).collect();
        assert_eq!(odd, [1, 3, 5, 7, 9]);
    }

    #[test]
    fn exercise_5_registry() {
        let mut registry = Registry::default();
        registry.register(Box::new(Echo));
        registry.register(Box::new(Add));
        registry.register(Box::new(Upper));
        registry.register(Box::new(Echo));
        assert_eq!(registry.names(), ["add", "upper", "echo"]);
        assert_eq!(registry.run("add 2 3 -1"), Ok(String::from("4")));
        assert_eq!(
            registry.run("upper fog lifts"),
            Ok(String::from("FOG LIFTS"))
        );
        assert_eq!(registry.run("add 2 x"), Ok(String::from("not a number: x")));
        assert_eq!(
            registry.run("launch"),
            Err(String::from(
                "unknown command \"launch\" (try: add, upper, echo)"
            ))
        );
        assert_eq!(registry.run("  "), Err(String::from("empty command")));
    }
}
