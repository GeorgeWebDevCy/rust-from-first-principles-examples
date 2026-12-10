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
pub mod query;
pub mod tokens;

mod error;

pub use error::LumenError;
pub use index::{DocId, Document, Index};
pub use query::{ParseError, Query};

use std::fs;

/// Reads each file into a new index, skipping files that contain only white space.
///
/// Fails on the first file that can't be read as UTF-8 text, or if every file was
/// empty.
pub fn index_files(paths: &[String]) -> Result<Index, LumenError> {
    let mut index = Index::new();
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
