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

pub mod folders;
pub mod index;
pub mod output;
pub mod pipeline;
pub mod query;
pub mod score;
pub mod store;
pub mod tokens;
pub mod topk;
pub mod walk;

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
use std::io;
use std::path::Path;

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
    index_paths(paths, tokenizer).map(|indexed| indexed.index)
}

/// An index, and the files in folders that were left out because they weren't
/// UTF-8 text.
#[derive(Debug)]
pub struct Indexed<T> {
    pub index: Index<T>,
    pub skipped: Vec<String>,
}

/// Indexes files and folders. A folder contributes every `.txt` and `.md` file in it,
/// at any depth (see [`walk::text_files`]).
///
/// A file named in `paths` must be readable UTF-8 text, or indexing fails, as
/// before. A file found in a folder that turns out not to be UTF-8 is skipped and
/// listed in [`Indexed::skipped`]: a folder of notes shouldn't become unsearchable
/// because of one stray file.
pub fn index_paths<T: Tokenizer>(paths: &[String], tokenizer: T) -> Result<Indexed<T>, LumenError> {
    let mut index = Index::with_tokenizer(tokenizer);
    let mut skipped = Vec::new();
    for path in paths {
        if Path::new(path).is_dir() {
            for file in walk::text_files(path)? {
                match read_text(&file) {
                    Ok(text) => add_unless_blank(&mut index, &file, text),
                    Err(LumenError::Read { source, .. })
                        if source.kind() == io::ErrorKind::InvalidData =>
                    {
                        skipped.push(file);
                    }
                    Err(error) => return Err(error),
                }
            }
        } else {
            let text = read_text(path)?;
            add_unless_blank(&mut index, path, text);
        }
    }
    if index.is_empty() {
        return Err(LumenError::NoDocuments);
    }
    Ok(Indexed { index, skipped })
}

fn read_text(path: &str) -> Result<String, LumenError> {
    fs::read_to_string(path).map_err(|source| LumenError::Read {
        path: path.to_string(),
        source,
    })
}

fn add_unless_blank<T: Tokenizer>(index: &mut Index<T>, path: &str, text: String) {
    if !text.trim().is_empty() {
        index.add(path, text);
    }
}
