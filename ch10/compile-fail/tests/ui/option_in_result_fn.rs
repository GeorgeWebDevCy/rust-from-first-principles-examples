fn first_word(text: &str) -> Result<String, String> {
    let word = text.split_whitespace().next()?;
    Ok(word.to_string())
}

fn main() {
    println!("{:?}", first_word("fog"));
}
