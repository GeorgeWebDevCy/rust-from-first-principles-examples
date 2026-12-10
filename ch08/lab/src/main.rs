//! Lab 8: `lumen-index <word> <files...>` indexes the files and searches for a word.
use std::env;
use std::fs;
use std::process;

use lumen_index::Index;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: lumen-index <word> <file>...");
        process::exit(2);
    }
    let mut index = Index::new();
    for path in &args[1..] {
        match fs::read_to_string(path) {
            Ok(text) => {
                index.add(path, text);
            }
            Err(error) => {
                eprintln!("lumen: cannot read {path}: {error}");
                process::exit(1);
            }
        }
    }
    println!(
        "indexed {} documents, {} terms",
        index.len(),
        index.term_count()
    );
    for (document, count) in index.search(&args[0]) {
        println!(
            "{count:>4}  {} ({} words): {}",
            document.path(),
            document.word_count(),
            document.title()
        );
    }
}
