//! Lab 10: `lumen-errors <query> <file>...`, with proper error reporting.
use std::env;
use std::process;

use lumen_errors::{report, run};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
        }
        Err(error) => {
            eprintln!("lumen: {}", report(&error));
            process::exit(error.exit_code());
        }
    }
}
