//! Lab 7: `lumen-tokens <file> <word>` lists where a word appears.
use std::env;
use std::fs;
use std::process;

use lumen_tokens::{find, tokenize};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: lumen-tokens <file> <word>");
        process::exit(2);
    }
    let (path, word) = (&args[1], &args[2]);
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("lumen: cannot read {path}: {error}");
            process::exit(1);
        }
    };
    let tokens = tokenize(&text);
    let found = find(&tokens, word);
    for token in &found {
        println!("{}:{}  {}", token.line, token.column, token.text);
    }
    println!("{} of {} words", found.len(), tokens.len());
}
