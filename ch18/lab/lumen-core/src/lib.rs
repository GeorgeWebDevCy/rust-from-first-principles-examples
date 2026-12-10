//! Lumen's core: tokenizing, indexing and querying plain-text documents.
//!
//! ```
//! use lumen_core::{Index, Query};
//!
//! let mut index = Index::new();
//! index.add("a.txt", String::from("Fog over the harbour."));
//! index.add("b.txt", String::from("Ships in the harbour."));
//!
//! let query = Query::parse("harbour NOT fog")?;
//! let hits = query.run(&index);
//! assert_eq!(hits.len(), 1);
//! assert_eq!(index.document(hits[0]).unwrap().path(), "b.txt");
//! # Ok::<(), lumen_core::ParseError>(())
//! ```

pub mod index;
pub mod output;
pub mod pipeline;
pub mod query;
pub mod score;
pub mod tokens;
pub mod topk;

mod error;

pub use error::LumenError;
pub use index::{DocId, Document, Index};
pub use output::{Formats, Hit, OutputFormat, Report};
pub use pipeline::Pipeline;
pub use query::{ParseError, Query};
pub use score::{Count, Scorer, TermStats, TfIdf};
pub use tokens::{Stemming, Tokenizer, Words};

/// Lumen's vector type, re-exported so users of `lumen-core` don't need a
/// second dependency.
pub use lumen_vector::Vector;

use std::fs;

/// Reads each file into a new index of words, skipping files that contain only
/// white space.
///
/// Fails on the first file that can't be read as UTF-8 text, or if every file was
/// empty.
pub fn index_files(paths: &[String]) -> Result<Index, LumenError> {
    index_files_with(paths, Words)
}

/// [`index_files`], with a tokenizer of your choice.
pub fn index_files_with<T: Tokenizer>(
    paths: &[String],
    tokenizer: T,
) -> Result<Index<T>, LumenError> {
    let mut index = Index::with_tokenizer(tokenizer);
    for path in paths {
        let text = fs::read_to_string(path).map_err(|source| LumenError::Read {
            path: path.clone(),
            source,
        })?;
        if !text.trim().is_empty() {
            index.add(path, text);
        }
    }
    if index.is_empty() {
        return Err(LumenError::NoDocuments);
    }
    Ok(index)
}
