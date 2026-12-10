//! Exercise 3: `--min-length` skips short words.
use std::fs;
use std::process;

use ch02_exercises::{count_words, most_common};
use clap::Parser;

#[derive(Parser)]
struct Args {
    /// The text file to read
    path: String,

    /// How many of the most common words to show
    #[arg(short, long, default_value_t = 5)]
    top: usize,

    /// Ignore words shorter than this many characters
    #[arg(short, long, default_value_t = 1)]
    min_length: usize,
}

fn main() {
    let args = Args::parse();
    let text = match fs::read_to_string(&args.path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("lumen: cannot read {}: {error}", args.path);
            process::exit(1);
        }
    };
    let mut counts = count_words(&text);
    counts.retain(|word, _| word.chars().count() >= args.min_length);
    let total: usize = counts.values().sum();
    println!("{total} words, {} different", counts.len());
    for (word, count) in most_common(&counts, args.top) {
        println!("{count:>4}  {word}");
    }
}
