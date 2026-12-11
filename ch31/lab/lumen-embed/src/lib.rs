//! Embeddings: one vector per text, placed so that texts with similar meanings
//! point in similar directions.
//!
//! An [`Embedder`] turns texts into vectors. [`HashingEmbedder`] needs no model
//! and gives the same numbers on every machine, which is what tests want. With
//! the `minilm` feature, `MiniLm` runs a real sentence model.
//!
//! ```
//! use lumen_embed::{Embedder, HashingEmbedder};
//!
//! let embedder = HashingEmbedder::new(256);
//! let vectors = embedder.embed(&["the harbour", "harbours", "a barn"])?;
//! let close = vectors[0].cosine_similarity(&vectors[1]).unwrap_or(0.0);
//! let far = vectors[0].cosine_similarity(&vectors[2]).unwrap_or(0.0);
//! assert!(close > far);
//! # Ok::<(), lumen_embed::EmbedError>(())
//! ```

use lumen_core::{DocId, Index, Tokenizer};
use lumen_vector::Vector;

#[cfg(feature = "minilm")]
mod minilm;
#[cfg(feature = "minilm")]
pub use minilm::MiniLm;

/// Whatever went wrong inside an embedder: a download, a tokenizer, a tensor
/// operation. They come from different crates, so any error will do.
pub type EmbedError = Box<dyn std::error::Error + Send + Sync>;

/// Turns texts into vectors of one fixed length.
pub trait Embedder {
    /// A short name, to tell which embedder made a set of vectors.
    fn name(&self) -> &str;

    /// The length of every vector this embedder returns.
    fn dimensions(&self) -> usize;

    /// One vector per text, in the same order. Embedding many texts in one
    /// call lets a model work on them as a batch.
    fn embed(&self, texts: &[&str]) -> Result<Vec<Vector>, EmbedError>;
}

/// An embedder with no model: each word, and each three-letter piece of a
/// word, adds or subtracts one in a position chosen by its hash. Texts that
/// share words and pieces of words point the same way. It knows nothing of
/// meaning: "boat" and "ferry" share nothing, so they come out unrelated.
#[derive(Debug, Clone, Copy)]
pub struct HashingEmbedder {
    dimensions: usize,
}

impl HashingEmbedder {
    /// # Panics
    ///
    /// If `dimensions` is zero.
    pub fn new(dimensions: usize) -> HashingEmbedder {
        assert!(dimensions > 0, "an embedding needs at least one dimension");
        HashingEmbedder { dimensions }
    }

    fn add(&self, vector: &mut Vector, feature: &str, weight: f32) {
        let hash = fnv1a(feature.as_bytes());
        // The top bit picks the sign, so unrelated features tend to cancel
        // rather than pile up in the same position.
        let sign = if hash >> 63 == 0 { 1.0 } else { -1.0 };
        let position = (hash % self.dimensions as u64) as usize;
        vector[position] += sign * weight;
    }

    fn embed_one(&self, text: &str) -> Vector {
        let mut vector = Vector::zeros(self.dimensions);
        for word in text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
        {
            let word = word.to_lowercase();
            self.add(&mut vector, &word, 1.0);
            // "<harbour>" gives "<ha", "har", ..., "ur>", so "harbours" shares
            // most of its pieces with "harbour".
            let padded: Vec<char> = format!("<{word}>").chars().collect();
            for piece in padded.windows(3) {
                let piece: String = piece.iter().collect();
                self.add(&mut vector, &piece, 0.5);
            }
        }
        // An empty text stays a zero vector, which is similar to nothing.
        vector.normalised().unwrap_or(vector)
    }
}

impl Embedder for HashingEmbedder {
    fn name(&self) -> &str {
        "hashing"
    }

    fn dimensions(&self) -> usize {
        self.dimensions
    }

    fn embed(&self, texts: &[&str]) -> Result<Vec<Vector>, EmbedError> {
        Ok(texts.iter().map(|text| self.embed_one(text)).collect())
    }
}

/// The 64-bit FNV-1a hash. The standard library's hasher is seeded at random
/// in each process; the embeddings must come out the same every run.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Splits `text` into passages of at most `size` words, each starting
/// `size - overlap` words after the last, so a sentence cut at one edge is
/// whole in the next passage. The passages borrow from `text`.
///
/// # Panics
///
/// If `overlap` is not less than `size`.
pub fn chunks(text: &str, size: usize, overlap: usize) -> Vec<&str> {
    assert!(
        overlap < size,
        "the overlap must be smaller than the passage"
    );
    // Where each word starts and ends, as byte offsets into `text`.
    let mut words = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        match (c.is_whitespace(), start) {
            (false, None) => start = Some(i),
            (true, Some(s)) => {
                words.push((s, i));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        words.push((s, text.len()));
    }
    let mut passages = Vec::new();
    let mut first = 0;
    while first < words.len() {
        let last = (first + size).min(words.len()) - 1;
        passages.push(&text[words[first].0..words[last].1]);
        if last == words.len() - 1 {
            break;
        }
        first += size - overlap;
    }
    passages
}

/// How long a passage is and how much neighbouring passages share, in words.
pub const PASSAGE_WORDS: usize = 120;
pub const PASSAGE_OVERLAP: usize = 20;

/// Ranks the documents `ids` by how close their meaning is to `text`, most
/// similar first. A document's score is that of its closest passage, so one
/// relevant paragraph in a long document still counts.
pub fn rank_by_meaning<T: Tokenizer>(
    index: &Index<T>,
    ids: &[DocId],
    text: &str,
    embedder: &dyn Embedder,
) -> Result<Vec<(DocId, f32)>, EmbedError> {
    let target = embedder
        .embed(&[text])?
        .pop()
        .ok_or("the embedder returned no vector")?;
    // One score per document, and every passage of every document, each
    // passage knowing which score it belongs to.
    let mut best: Vec<(DocId, f32)> = Vec::new();
    let mut owners = Vec::new();
    let mut passages = Vec::new();
    for &id in ids {
        if let Some(document) = index.document(id) {
            best.push((id, f32::NEG_INFINITY));
            for passage in chunks(document.text(), PASSAGE_WORDS, PASSAGE_OVERLAP) {
                owners.push(best.len() - 1);
                passages.push(passage);
            }
        }
    }
    // All the passages in one call, so a model can batch them.
    let vectors = embedder.embed(&passages)?;
    if vectors.len() != passages.len() {
        return Err("the embedder returned the wrong number of vectors".into());
    }
    for (&owner, vector) in owners.iter().zip(&vectors) {
        let similarity = vector.cosine_similarity(&target).unwrap_or(0.0);
        best[owner].1 = best[owner].1.max(similarity);
    }
    // A document with no words had no passages; it's similar to nothing.
    for (_, score) in &mut best {
        if *score == f32::NEG_INFINITY {
            *score = 0.0;
        }
    }
    best.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashing_is_the_same_every_time() {
        let embedder = HashingEmbedder::new(64);
        let a = embedder.embed(&["Fog over the harbour"]).unwrap();
        let b = embedder.embed(&["fog OVER the harbour!"]).unwrap();
        assert_eq!(a, b);
        assert!((a[0].norm() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn empty_text_is_a_zero_vector() {
        let vectors = HashingEmbedder::new(8).embed(&[""]).unwrap();
        assert_eq!(vectors[0], Vector::zeros(8));
    }

    #[test]
    fn chunks_overlap_and_cover_every_word() {
        let text = "one two three four five six seven";
        assert_eq!(
            chunks(text, 3, 1),
            ["one two three", "three four five", "five six seven"]
        );
        assert_eq!(chunks(text, 10, 2), [text]);
        assert_eq!(chunks("  spaced\n out  ", 1, 0), ["spaced", "out"]);
        assert!(chunks("   ", 4, 1).is_empty());
    }

    #[test]
    fn a_short_tail_is_its_own_passage() {
        assert_eq!(chunks("a b c d e", 2, 0), ["a b", "c d", "e"]);
    }
}
