//! Lab 6 starting point: Lumen with far more copying than it needs.
//! It works and its tests pass. Your job is to make it borrow instead.
use std::collections::HashMap;
use std::fs;
use std::process;

use clap::Parser;

/// Count the words in text files and show the most common ones.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The text files to read
    #[arg(required = true)]
    paths: Vec<String>,

    /// How many of the most common words to show
    #[arg(short, long, default_value_t = 5)]
    top: usize,
}

fn main() {
    let args = Args::parse();
    let mut combined: HashMap<String, usize> = HashMap::new();
    for path in args.paths.clone() {
        let text = match fs::read_to_string(path.clone()) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("lumen: cannot read {path}: {error}");
                process::exit(1);
            }
        };
        let counts = count_words(text.clone());
        println!("{path}: {} words", total(counts.clone()));
        combined = merge(combined.clone(), counts.clone());
    }
    println!(
        "total: {} words, {} different",
        total(combined.clone()),
        combined.len()
    );
    for (word, count) in most_common(combined.clone(), args.top) {
        println!("{count:>4}  {word}");
    }
}

fn normalise(word: String) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

fn count_words(text: String) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let word = normalise(word.to_string());
        if !word.is_empty() {
            let current = counts.get(&word).cloned().unwrap_or(0);
            counts.insert(word.clone(), current + 1);
        }
    }
    counts
}

fn total(counts: HashMap<String, usize>) -> usize {
    counts.values().sum()
}

fn merge(mut into: HashMap<String, usize>, from: HashMap<String, usize>) -> HashMap<String, usize> {
    for (word, count) in from.clone() {
        let current = into.get(&word).cloned().unwrap_or(0);
        into.insert(word.clone(), current + count);
    }
    into
}

fn most_common(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut pairs: Vec<(String, usize)> = Vec::new();
    for (word, count) in counts.clone() {
        pairs.push((word.clone(), count));
    }
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    pairs.truncate(n);
    pairs
}
