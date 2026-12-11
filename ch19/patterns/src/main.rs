//! Regular expressions with the `regex` crate.
use std::sync::LazyLock;

use regex::Regex;

/// Compiled once, the first time it's used, then shared.
static DATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?<day>\d{2})/(?<month>\d{2})/(?<year>\d{4})").unwrap());

fn main() {
    let log = "Shipped 12/03/2026, returned 02/04/2026, reshipped 19/04/2026.";

    // Is there a match, and where is the first one?
    println!("is_match: {}", DATE.is_match(log));
    if let Some(found) = DATE.find(log) {
        println!(
            "first: {:?} at {}..{}",
            found.as_str(),
            found.start(),
            found.end()
        );
    }

    // Capture groups, by name.
    for caps in DATE.captures_iter(log) {
        println!(
            "year {} month {} day {}",
            &caps["year"], &caps["month"], &caps["day"]
        );
    }

    // Replacing, with groups in the replacement: dates become ISO 8601.
    println!("{}", DATE.replace_all(log, "$year-$month-$day"));

    // Unicode by default: `\w` and `\b` know other scripts.
    let words = Regex::new(r"\b\w+\b").unwrap();
    let greek: Vec<&str> = words
        .find_iter("Ὁ Ὀδυσσεύς, καλῶς!")
        .map(|m| m.as_str())
        .collect();
    println!("{greek:?}");

    // `(?i)` ignores case; `split` splits on matches.
    let separators = Regex::new(r"(?i)\s*\band\b\s*|\s*,\s*").unwrap();
    let items: Vec<&str> = separators
        .split("fog, ships AND gulls and the harbour")
        .collect();
    println!("{items:?}");

    // A pattern from a user may not compile: that's an error, not a panic.
    for pattern in [r"fog|mist", r"(unclosed"] {
        check(pattern);
    }
}

/// Compiles a pattern that came from outside the program, such as an argument.
fn check(pattern: &str) {
    match Regex::new(pattern) {
        Ok(regex) => println!("{pattern:?} compiled: {:?}", regex.find("misty")),
        // The message quotes the pattern and points at the problem. Its last line
        // says what the problem is.
        Err(error) => println!(
            "{pattern:?}: {}",
            error.to_string().lines().last().unwrap_or("")
        ),
    }
}
