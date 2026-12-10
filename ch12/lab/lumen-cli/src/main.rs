//! `lumen`: search plain-text files with AND, OR and NOT.
use std::error::Error;
use std::process;

use clap::Parser;
use lumen_core::{LumenError, Query, index_files};

/// Search plain-text files with AND, OR and NOT.
#[derive(Parser)]
#[command(name = "lumen", version)]
struct Args {
    /// The query, such as "fog AND NOT (ships OR gulls)"
    query: String,
    /// The files to search
    #[arg(required = true)]
    files: Vec<String>,
}

fn run(args: &Args) -> Result<(), LumenError> {
    let query = Query::parse(&args.query)?;
    let index = index_files(&args.files)?;
    println!("query: {}", query.to_text());
    let found = query.run(&index);
    for id in &found {
        if let Some(document) = index.document(*id) {
            println!("  {}: {}", document.path(), document.title());
        }
    }
    println!("{} of {} documents match", found.len(), index.len());
    Ok(())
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
