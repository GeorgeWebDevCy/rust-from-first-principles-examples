use std::collections::HashMap;
use std::fs;
use std::io;
use std::process;

use clap::Parser;

/// Count the words in a text file and show the most common ones.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The text file to read
    path: String,

    /// How many of the most common words to show
    #[arg(short, long, default_value_t = 5)]
    top: usize,
}

fn main() {
    let args = Args::parse();
    if let Err(error) = run(&args) {
        eprintln!("lumen: cannot read {}: {error}", args.path);
        process::exit(1);
    }
}

fn run(args: &Args) -> Result<(), io::Error> {
    let text = fs::read_to_string(&args.path)?;
    let counts = count_words(&text);
    let total: usize = counts.values().sum();
    println!("{total} words, {} different", counts.len());
    for (word, count) in most_common(&counts, args.top) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}

fn normalise(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let word = normalise(word);
        if !word.is_empty() {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    counts
}

fn most_common(counts: &HashMap<String, usize>, n: usize) -> Vec<(&str, usize)> {
    let mut pairs: Vec<(&str, usize)> = counts
        .iter()
        .map(|(word, count)| (word.as_str(), *count))
        .collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    pairs.truncate(n);
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalise_strips_punctuation_and_case() {
        assert_eq!(normalise("Ships."), "ships");
        assert_eq!(normalise("\"Hello,\""), "hello");
        assert_eq!(normalise("--"), "");
    }

    #[test]
    fn counts_repeated_words_together() {
        let counts = count_words("The ship. the SHIP, a ship!");
        assert_eq!(counts["ship"], 3);
        assert_eq!(counts["the"], 2);
        assert_eq!(counts["a"], 1);
        assert_eq!(counts.len(), 3);
    }

    #[test]
    fn most_common_sorts_by_count_then_alphabetically() {
        let counts = count_words("b a c b a b");
        assert_eq!(most_common(&counts, 2), vec![("b", 3), ("a", 2)]);
        assert_eq!(most_common(&counts, 10).len(), 3);
    }
}
