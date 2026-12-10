//! Closures in the standard library: lazy defaults, transforming values inside
//! `Option` and `Result`, sorting, keeping, and splitting.
use std::collections::HashMap;

fn default_title() -> String {
    println!("  (computing the default title)");
    String::from("untitled")
}

fn main() {
    // `unwrap_or` evaluates its argument first, whether or not it's needed.
    // `unwrap_or_else` takes a closure, or a function, and calls it only for `None`.
    for title in [Some(String::from("Lumen")), None] {
        println!("unwrap_or:");
        let a = title.clone().unwrap_or(default_title());
        println!("unwrap_or_else:");
        let b = title.unwrap_or_else(default_title);
        println!("{a} {b}");
    }

    // `map` changes the value inside an `Option`; `map_err` changes a `Result`'s error.
    let words = Some("fog over the harbour").map(|text| text.split_whitespace().count());
    let port = "80a"
        .parse::<u16>()
        .map_err(|error| format!("bad port: {error}"));
    println!("{words:?} {port:?}");

    // Sorting by a key, or by a comparison.
    let mut names = vec!["Ships", "anchor", "Fog", "harbour"];
    names.sort();
    println!("sort:        {names:?}");
    names.sort_by_key(|name| name.to_lowercase());
    println!("sort_by_key: {names:?}");
    names.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));
    println!("sort_by:     {names:?}");

    // Keep only the elements the closure accepts.
    let mut scores = vec![3, 18, 7, 42, 11];
    let cutoff = 10;
    scores.retain(|&score| score >= cutoff);
    println!("retain: {scores:?}");

    // Compute a value only when the key is missing.
    let mut lengths: HashMap<&str, usize> = HashMap::new();
    for word in ["fog", "harbour", "fog"] {
        let length = lengths.entry(word).or_insert_with(|| {
            println!("  measuring {word}");
            word.len()
        });
        println!("{word}: {length}");
    }

    // Split wherever the closure says a character is a separator.
    let parts: Vec<&str> = "fog,ships;harbour gulls"
        .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .collect();
    println!("split: {parts:?}");
}
