// `Embedding` is `#[non_exhaustive]`: another crate must allow for variants
// added later.
use ch33_api::Embedding;

fn describe(embedding: Embedding) -> &'static str {
    match embedding {
        Embedding::Hashing => "fast, no model",
        Embedding::MiniLm => "meaning, needs a model",
    }
}

fn main() {
    println!("{}", describe(Embedding::Hashing));
}
