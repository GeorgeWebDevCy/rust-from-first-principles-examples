use std::env;
use std::error::Error;
use std::fs;

fn word_count(path: &str) -> Result<usize, Box<dyn Error>> {
    let text = fs::read_to_string(path)?;
    let limit: usize = match env::var("WORD_LIMIT") {
        Ok(value) => value.parse()?,
        Err(_) => 1000,
    };
    let words = text.split_whitespace().count();
    if words > limit {
        return Err(format!("{path} has {words} words, over the limit of {limit}").into());
    }
    Ok(words)
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or("usage: boxed <file>")?;
    let words = word_count(&path)?;
    println!("{path}: {words} words");
    Ok(())
}
