//! `Deref` for a wrapper that keeps an invariant, and `Drop` for clean-up code.
use std::ops::Deref;

/// A vector that is always sorted. It derefs to a slice, so every read-only slice
/// method works on it, but there's no `DerefMut`: changes must go through `insert`,
/// which keeps the order.
#[derive(Debug)]
struct Sorted<T>(Vec<T>);

impl<T: Ord> Sorted<T> {
    fn new(mut items: Vec<T>) -> Sorted<T> {
        items.sort();
        Sorted(items)
    }

    fn insert(&mut self, item: T) {
        let at = match self.0.binary_search(&item) {
            Ok(i) | Err(i) => i,
        };
        self.0.insert(at, item);
    }
}

impl<T> Deref for Sorted<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.0
    }
}

/// Prints when it's created and when it's dropped.
struct Noisy(&'static str);

impl Noisy {
    fn new(name: &'static str) -> Noisy {
        println!("  create {name}");
        Noisy(name)
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  drop {}", self.0);
    }
}

/// A guard: records "end" however the block it guards is left.
struct Section<'a> {
    log: &'a mut Vec<String>,
    name: &'static str,
}

impl<'a> Section<'a> {
    fn start(log: &'a mut Vec<String>, name: &'static str) -> Section<'a> {
        log.push(format!("start {name}"));
        Section { log, name }
    }
}

impl Drop for Section<'_> {
    fn drop(&mut self) {
        self.log.push(format!("end {}", self.name));
    }
}

fn risky(log: &mut Vec<String>, fail: bool) -> Result<(), String> {
    let _section = Section::start(log, if fail { "failing" } else { "working" });
    if fail {
        return Err(String::from("gave up early"));
    }
    Ok(())
}

fn main() {
    let mut words = Sorted::new(vec!["ships", "fog", "lumen"]);
    words.insert("anchor");
    // Slice methods, through `Deref`:
    println!(
        "{:?} len {} first {:?}",
        &words[..],
        words.len(),
        words.first()
    );
    println!("contains \"fog\"? {}", words.binary_search(&"fog").is_ok());

    println!("drop order:");
    {
        let _a = Noisy::new("a");
        let _b = Noisy::new("b");
        println!("  end of block");
    }

    println!("dropped early:");
    let c = Noisy::new("c");
    drop(c);
    println!("  after drop(c)");

    let mut log = Vec::new();
    let _ = risky(&mut log, false);
    let _ = risky(&mut log, true);
    println!("log: {log:?}");
}
