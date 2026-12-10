//! `lumen`: search plain-text files with AND, OR and NOT, and rank the results.
use std::error::Error;
use std::process;

use clap::{Parser, ValueEnum};
use lumen_core::{
    Count, Index, LumenError, Query, Scorer, Stemming, TfIdf, Tokenizer, index_files,
    index_files_with,
};

/// Search plain-text files with AND, OR and NOT.
#[derive(Parser)]
#[command(name = "lumen", version)]
struct Args {
    /// The query, such as "fog AND NOT (ships OR gulls)"
    query: String,
    /// The files to search
    #[arg(required = true)]
    files: Vec<String>,
    /// How to rank the matching documents
    #[arg(long, value_enum, default_value_t = Ranking::Count)]
    rank: Ranking,
    /// Treat simple plurals as the same word ("ships" finds "ship")
    #[arg(long)]
    stem: bool,
}

/// The scorers a user can choose on the command line.
#[derive(Clone, Copy, ValueEnum)]
enum Ranking {
    /// Most occurrences first
    Count,
    /// Rarer and denser words count for more
    Tfidf,
}

fn run(args: &Args) -> Result<(), LumenError> {
    let query = Query::parse(&args.query)?;
    // Each tokenizer is a different type, so each needs its own call.
    if args.stem {
        search(args, &query, &index_files_with(&args.files, Stemming)?);
    } else {
        search(args, &query, &index_files(&args.files)?);
    }
    Ok(())
}

/// Picks the scorer. Every arm calls a different copy of `print_ranked`.
fn search<T: Tokenizer>(args: &Args, query: &Query, index: &Index<T>) {
    match args.rank {
        Ranking::Count => print_ranked(query, index, &Count),
        Ranking::Tfidf => print_ranked(query, index, &TfIdf),
    }
}

fn print_ranked<T: Tokenizer, S: Scorer>(query: &Query, index: &Index<T>, scorer: &S) {
    println!("query: {} (ranked by {})", query.to_text(), S::NAME);
    let ranked = query.ranked(index, scorer);
    for (id, score) in &ranked {
        if let Some(document) = index.document(*id) {
            println!("  {score:6.2}  {}: {}", document.path(), document.title());
        }
    }
    println!("{} of {} documents match", ranked.len(), index.len());
}

/// The error and each of its causes, joined with ": ".
fn report(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut current = error.source();
    while let Some(cause) = current {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        current = cause.source();
    }
    text
}

fn main() {
    let args = Args::parse();
    if let Err(error) = run(&args) {
        eprintln!("lumen: {}", report(&error));
        process::exit(error.exit_code());
    }
}
