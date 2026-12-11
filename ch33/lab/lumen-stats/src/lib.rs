//! Statistics about the documents in a Lumen index: a Polars data frame with one
//! row per document, a summary of each folder, and the most similar pairs of
//! documents, found with one matrix product in ndarray.
use std::fs::File;
use std::path::Path;

use lumen_core::{DocId, Document, Index, Tokenizer};
use ndarray::{Array2, ArrayView1};
use polars::prelude::*;

// Callers name these types without depending on Polars themselves.
pub use polars::prelude::{DataFrame, PolarsError};

/// The documents of `index`, in id order.
fn all_documents<T>(index: &Index<T>) -> Vec<&Document> {
    (0..index.len())
        .filter_map(|id| index.document(DocId(id)))
        .collect()
}

/// The folder part of a path, with "/" between folders; "." for a bare file name.
pub fn folder_of(path: &str) -> String {
    let path = path.replace('\\', "/");
    match path.rsplit_once('/') {
        Some((folder, _)) if !folder.is_empty() => folder.to_string(),
        Some(_) => String::from("/"),
        None => String::from("."),
    }
}

/// One row per document and one column per vocabulary term: how often the
/// document uses the term.
pub fn term_matrix<T: Tokenizer>(index: &Index<T>) -> Array2<f32> {
    let documents = all_documents(index);
    let mut matrix = Array2::zeros((documents.len(), index.term_count()));
    for (mut row, document) in matrix.rows_mut().into_iter().zip(&documents) {
        let vector = index.term_vector(document.text());
        row.assign(&ArrayView1::from(vector.as_ref()));
    }
    matrix
}

/// One row per document: its path, folder and title, how many words it has, how
/// many different terms, and `variety`, the share of its words that are different.
pub fn documents<T: Tokenizer>(index: &Index<T>) -> PolarsResult<DataFrame> {
    let matrix = term_matrix(index);
    let mut paths = Vec::new();
    let mut folders = Vec::new();
    let mut titles = Vec::new();
    let mut words = Vec::new();
    let mut terms = Vec::new();
    for (row, document) in matrix.rows().into_iter().zip(all_documents(index)) {
        paths.push(document.path());
        folders.push(folder_of(document.path()));
        titles.push(document.title());
        words.push(document.word_count() as u64);
        terms.push(row.iter().filter(|&&count| count > 0.0).count() as u64);
    }
    let frame = df!(
        "path" => paths,
        "folder" => folders,
        "title" => titles,
        "words" => words,
        "terms" => terms,
    )?;
    frame
        .lazy()
        .with_column(
            (col("terms").cast(DataType::Float64) / col("words").cast(DataType::Float64))
                .alias("variety"),
        )
        .collect()
}

/// One row per folder, alphabetically: how many documents it holds, their words
/// in total and on average, and their average variety. `documents` is the frame
/// [`documents`] returns.
pub fn folders(documents: &DataFrame) -> PolarsResult<DataFrame> {
    documents
        .clone()
        .lazy()
        .group_by([col("folder")])
        .agg([
            len().alias("documents"),
            col("words").sum().alias("words"),
            col("words").mean().alias("mean_words"),
            col("variety").mean().alias("mean_variety"),
        ])
        .sort(["folder"], SortMultipleOptions::default())
        .collect()
}

/// Two documents and the cosine similarity of their term vectors.
#[derive(Debug, Clone, PartialEq)]
pub struct Pair {
    pub first: String,
    pub second: String,
    pub similarity: f32,
}

/// The `n` most similar pairs of different documents, most similar first. Pairs
/// with nothing in common are left out.
///
/// It scales every row of the term matrix to length 1; then one product of the
/// matrix with its transpose gives the cosine similarity of every pair at once.
pub fn similar_pairs<T: Tokenizer>(index: &Index<T>, n: usize) -> Vec<Pair> {
    let mut matrix = term_matrix(index);
    for mut row in matrix.rows_mut() {
        let length = row.dot(&row).sqrt();
        if length > 0.0 {
            row.mapv_inplace(|count| count / length);
        }
    }
    let similarity = matrix.dot(&matrix.t());

    // The matrix is symmetric and its diagonal compares each document with
    // itself, so only the entries above the diagonal are new.
    let mut pairs = Vec::new();
    for ((i, j), &value) in similarity.indexed_iter() {
        if i < j && value > 0.0 {
            pairs.push((i, j, value));
        }
    }
    pairs.sort_by(|a, b| b.2.total_cmp(&a.2).then((a.0, a.1).cmp(&(b.0, b.1))));
    pairs.truncate(n);

    let documents = all_documents(index);
    pairs
        .into_iter()
        .map(|(i, j, similarity)| Pair {
            first: documents[i].path().to_string(),
            second: documents[j].path().to_string(),
            similarity,
        })
        .collect()
}

/// Writes `frame` to `path` as CSV or Parquet, chosen by the extension.
pub fn write_table(frame: &mut DataFrame, path: &Path) -> PolarsResult<()> {
    let extension = path.extension().and_then(|extension| extension.to_str());
    match extension {
        Some("csv") => {
            CsvWriter::new(File::create(path)?).finish(frame)?;
        }
        Some("parquet") => {
            ParquetWriter::new(File::create(path)?).finish(frame)?;
        }
        _ => polars_bail!(InvalidOperation: "the file name should end in .csv or .parquet"),
    }
    Ok(())
}
