//! Lab 9: `lumen-query <query> <files...>` finds the files matching a query.
use std::env;
use std::fs;
use std::process;

use lumen_index::Index;
use lumen_query::Query;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: lumen-query <query> <file>...");
        process::exit(2);
    }
    let query = match Query::parse(&args[0]) {
        Ok(query) => query,
        Err(error) => {
            eprintln!("lumen: bad query: {}", error.message());
            process::exit(2);
        }
    };
    let mut index = Index::new();
    for path in &args[1..] {
        let Ok(text) = fs::read_to_string(path) else {
            eprintln!("lumen: cannot read {path}");
            process::exit(1);
        };
        index.add(path, text);
    }
    println!("query: {}", query.to_text());
    let found = query.run(&index);
    for id in &found {
        if let Some(document) = index.document(*id) {
            println!("  {}: {}", document.path(), document.title());
        }
    }
    println!("{} of {} documents match", found.len(), index.len());
}
