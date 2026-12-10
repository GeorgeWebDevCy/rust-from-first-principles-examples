//! Equality, ordering and hashing: derived, written by hand, and kept consistent.
use std::cmp::{Ordering, Reverse};
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

/// Two copies of a book are the same book if they share an ISBN, whatever the
/// title or condition says.
#[derive(Debug)]
struct Book {
    isbn: String,
    title: String,
    condition: &'static str,
}

impl PartialEq for Book {
    fn eq(&self, other: &Book) -> bool {
        self.isbn == other.isbn
    }
}

impl Eq for Book {}

/// A tag that ignores case: "Rust" and "rust" are the same tag. `Hash` must agree
/// with `Eq`, so it hashes the lower-case form too.
#[derive(Debug, Clone)]
struct Tag(String);

impl PartialEq for Tag {
    fn eq(&self, other: &Tag) -> bool {
        self.0.to_lowercase() == other.0.to_lowercase()
    }
}

impl Eq for Tag {}

impl Hash for Tag {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.to_lowercase().hash(state);
    }
}

/// Derived ordering compares fields in the order they're declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

/// Derived ordering for enums follows the order of the variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Priority {
    Low,
    Normal,
    Urgent,
}

#[derive(Debug)]
struct Task {
    name: &'static str,
    priority: Priority,
    minutes: u32,
}

/// Tasks sort by priority, most urgent first, then shortest first. Written by hand
/// because the order isn't the order of the fields.
impl Ord for Task {
    fn cmp(&self, other: &Task) -> Ordering {
        other
            .priority
            .cmp(&self.priority)
            .then(self.minutes.cmp(&other.minutes))
    }
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Task) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Task {
    fn eq(&self, other: &Task) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Task {}

fn main() {
    let first = Book {
        isbn: String::from("978-0-00-000001-1"),
        title: String::from("Lumen"),
        condition: "new",
    };
    let second = Book {
        isbn: String::from("978-0-00-000001-1"),
        title: String::from("LUMEN (2nd printing)"),
        condition: "worn",
    };
    println!(
        "{:?} == {:?}? {}",
        first.title,
        second.title,
        first == second
    );
    println!("conditions: {} and {}", first.condition, second.condition);

    let mut tags = HashSet::new();
    for word in ["Rust", "rust", "AI", "RUST", "ai", "search"] {
        tags.insert(Tag(word.to_string()));
    }
    println!("{} distinct tags", tags.len());

    let mut versions = vec![
        Version {
            major: 1,
            minor: 10,
            patch: 0,
        },
        Version {
            major: 1,
            minor: 9,
            patch: 3,
        },
        Version {
            major: 0,
            minor: 99,
            patch: 0,
        },
    ];
    versions.sort();
    let mut names = Vec::new();
    for v in &versions {
        names.push(format!("{}.{}.{}", v.major, v.minor, v.patch));
    }
    println!("versions: {}", names.join(" < "));
    println!("max priority: {:?}", Priority::Low.max(Priority::Urgent));

    let mut tasks = vec![
        Task {
            name: "email",
            priority: Priority::Low,
            minutes: 5,
        },
        Task {
            name: "outage",
            priority: Priority::Urgent,
            minutes: 60,
        },
        Task {
            name: "review",
            priority: Priority::Normal,
            minutes: 30,
        },
        Task {
            name: "page",
            priority: Priority::Urgent,
            minutes: 10,
        },
    ];
    tasks.sort();
    let mut order = Vec::new();
    for task in &tasks {
        order.push(task.name);
    }
    println!("tasks: {}", order.join(", "));

    let nan = f64::NAN;
    let copy = nan;
    let mut scores = vec![2.5, -1.0, nan, 9.75];
    println!("2.5 < NaN? {}  NaN == NaN? {}", 2.5 < nan, nan == copy);
    scores.sort_by(|a, b| a.total_cmp(b));
    println!("sorted with total_cmp: {scores:?}");

    let mut words = vec!["fog", "harbour", "ships"];
    words.sort_by_key(|w| Reverse(w.len()));
    println!("longest first: {words:?}");
}
