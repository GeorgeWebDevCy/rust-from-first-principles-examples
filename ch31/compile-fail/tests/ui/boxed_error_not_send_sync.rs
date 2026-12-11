// The tokenizers crate returns Box<dyn Error + Send + Sync>. A plain
// Box<dyn Error> can't be made from it with `?`.
use std::error::Error;

use tokenizers::Tokenizer;

fn main() -> Result<(), Box<dyn Error>> {
    let tokenizer = Tokenizer::from_file("tokenizer.json")?;
    println!("{}", tokenizer.get_vocab_size(true));
    Ok(())
}
