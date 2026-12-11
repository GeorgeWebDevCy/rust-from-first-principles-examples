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

// Code made by `#[derive(Record)]` names `::lumen_core::Record`. Inside this crate,
// that path needs the crate to be known by its own name too.
extern crate self as lumen_core;

pub mod arena;
pub mod folders;
pub mod index;
pub mod output;
pub mod parallel;
pub mod pipeline;
pub mod query;
pub mod record;
pub mod score;
pub mod store;
pub mod tokens;
pub mod topk;
pub mod vocab;
pub mod walk;

mod error;

pub use error::LumenError;
pub use index::{Analysed, DocId, Document, Index};
pub use output::{Formats, Hit, OutputFormat, Report};
pub use pipeline::Pipeline;
pub use query::{ParseError, Query};
pub use record::Record;
pub use score::{Count, Scorer, TermStats, TfIdf};
pub use tokens::{Stemming, Tokenizer, Words};

/// Lumen's vector type, re-exported so users of `lumen-core` don't need a
/// second dependency.
pub use lumen_vector::Vector;

use std::fs;
use std::io;
use std::path::Path;

use parallel::parallel_map;

/// Reads each file into a new index of words, skipping files that contain only
/// white space.
///
/// Fails on the first file that can't be read as UTF-8 text, or if every file was
/// empty.
pub fn index_files(paths: &[String]) -> Result<Index, LumenError> {
    index_files_with(paths, Words)
}

/// [`index_files`], with a tokenizer of your choice.
pub fn index_files_with<T: Tokenizer + Sync>(
    paths: &[String],
    tokenizer: T,
) -> Result<Index<T>, LumenError> {
    index_paths(paths, tokenizer, parallel::default_jobs()).map(|indexed| indexed.index)
}

/// An index, and the files in folders that were left out because they weren't
/// UTF-8 text.
#[derive(Debug)]
pub struct Indexed<T> {
    pub index: Index<T>,
    pub skipped: Vec<String>,
}

/// Indexes files and folders, reading and tokenizing on up to `jobs` threads. A
/// folder contributes every `.txt` and `.md` file in it, at any depth (see
/// [`walk::text_files`]).
///
/// A file named in `paths` must be readable UTF-8 text, or indexing fails. A file
/// found in a folder that turns out not to be UTF-8 is skipped and listed in
/// [`Indexed::skipped`]: a folder of notes shouldn't become unsearchable because of
/// one stray file. The index, the skipped files and any error are the same whatever
/// the number of jobs.
pub fn index_paths<T: Tokenizer + Sync>(
    paths: &[String],
    tokenizer: T,
    jobs: usize,
) -> Result<Indexed<T>, LumenError> {
    // Listing the files is quick, and done first, on this thread.
    let mut files = Vec::new();
    for path in paths {
        if Path::new(path).is_dir() {
            for file in walk::text_files(path)? {
                files.push((file, Origin::Folder));
            }
        } else {
            files.push((path.clone(), Origin::Named));
        }
    }

    // Reading and tokenizing are slow, and done in parallel.
    let mut index = Index::with_tokenizer(tokenizer);
    let outcomes = parallel_map(files, jobs, |(file, origin)| prepare(&index, file, origin));

    // Inserting is quick, and done in order, so that document ids and the first error
    // reported don't depend on which thread finished first.
    let mut skipped = Vec::new();
    for outcome in outcomes {
        match outcome? {
            Outcome::Ready(document) => {
                index.insert(document);
            }
            Outcome::Blank => {}
            Outcome::Skipped(file) => skipped.push(file),
        }
    }
    if index.is_empty() {
        return Err(LumenError::NoDocuments);
    }
    Ok(Indexed { index, skipped })
}

/// Where a file to index came from.
enum Origin {
    /// Named on the command line: it must be readable.
    Named,
    /// Found in a folder: if it isn't UTF-8, it's skipped.
    Folder,
}

/// What became of one file.
enum Outcome {
    Ready(Analysed),
    Blank,
    Skipped(String),
}

/// Reads and analyses one file. Runs on any thread, with shared access to the index.
fn prepare<T: Tokenizer>(
    index: &Index<T>,
    file: String,
    origin: Origin,
) -> Result<Outcome, LumenError> {
    match (read_text(&file), origin) {
        (Ok(text), _) if text.trim().is_empty() => Ok(Outcome::Blank),
        (Ok(text), _) => Ok(Outcome::Ready(index.analyse(&file, text))),
        (Err(LumenError::Read { source, .. }), Origin::Folder)
            if source.kind() == io::ErrorKind::InvalidData =>
        {
            Ok(Outcome::Skipped(file))
        }
        (Err(error), _) => Err(error),
    }
}

fn read_text(path: &str) -> Result<String, LumenError> {
    fs::read_to_string(path).map_err(|source| LumenError::Read {
        path: path.to_string(),
        source,
    })
}
