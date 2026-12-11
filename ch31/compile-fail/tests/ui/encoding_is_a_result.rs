// Encoding can fail, so the ids are inside a Result.
use tokenizers::Tokenizer;

fn ids(tokenizer: &Tokenizer, text: &str) -> Vec<u32> {
    tokenizer.encode(text, false).get_ids().to_vec()
}

fn main() {
    let _ = ids;
}
