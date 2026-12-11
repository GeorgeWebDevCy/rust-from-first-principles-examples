use std::fs;
use std::path::Path;

use lumen_core::Index;
use lumen_stats::{documents, folder_of, folders, similar_pairs, write_table};
use polars::prelude::*;

/// The sample library's five documents, in four folders.
const FILES: [&str; 5] = [
    "library/coast/harbour.txt",
    "library/coast/lighthouse/keeper.md",
    "library/coast/lighthouse/log.txt",
    "library/inland/fields.txt",
    "library/inland/mill/wheel.txt",
];

/// The sample library, indexed under short paths.
fn library() -> Index {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut index = Index::new();
    for file in FILES {
        index.add(file, fs::read_to_string(root.join(file)).unwrap());
    }
    index
}

/// The values of a column of whole numbers.
fn numbers(frame: &DataFrame, name: &str) -> Vec<u64> {
    let column = frame.column(name).unwrap().cast(&DataType::UInt64).unwrap();
    column.u64().unwrap().into_no_null_iter().collect()
}

#[test]
fn folders_use_forward_slashes() {
    assert_eq!(folder_of("library/coast/harbour.txt"), "library/coast");
    assert_eq!(folder_of(r"library\inland\fields.txt"), "library/inland");
    assert_eq!(folder_of("/notes.txt"), "/");
    assert_eq!(folder_of("notes.txt"), ".");
}

#[test]
fn one_row_per_document() {
    let table = documents(&library()).unwrap();
    assert_eq!(table.shape(), (5, 6));
    let names: Vec<&str> = table
        .get_column_names()
        .into_iter()
        .map(|name| name.as_str())
        .collect();
    assert_eq!(
        names,
        ["path", "folder", "title", "words", "terms", "variety"]
    );
    assert_eq!(numbers(&table, "words"), [14, 15, 9, 10, 9]);
    // harbour.txt has "the" four times and "fog" twice: 14 words, 10 different.
    assert_eq!(numbers(&table, "terms"), [10, 10, 8, 9, 8]);
    let variety = table.column("variety").unwrap().f64().unwrap().get(0);
    assert!((variety.unwrap() - 10.0 / 14.0).abs() < 1e-12);
}

#[test]
fn one_row_per_folder_in_order() {
    let summary = folders(&documents(&library()).unwrap()).unwrap();
    let folder = summary.column("folder").unwrap().str().unwrap();
    let names: Vec<&str> = (0..folder.len()).filter_map(|i| folder.get(i)).collect();
    assert_eq!(
        names,
        [
            "library/coast",
            "library/coast/lighthouse",
            "library/inland",
            "library/inland/mill"
        ]
    );
    assert_eq!(numbers(&summary, "documents"), [1, 2, 1, 1]);
    assert_eq!(numbers(&summary, "words"), [14, 24, 10, 9]);
}

#[test]
fn most_similar_pairs_first() {
    let pairs = similar_pairs(&library(), 3);
    assert_eq!(pairs.len(), 3);
    assert_eq!(pairs[0].first, "library/coast/harbour.txt");
    assert_eq!(pairs[0].second, "library/coast/lighthouse/keeper.md");
    assert!((pairs[0].similarity - 0.6835).abs() < 1e-4);
    for pair in pairs.windows(2) {
        assert!(pair[0].similarity >= pair[1].similarity);
    }
    // Ten pairs of five documents at most, and never a document with itself.
    let all = similar_pairs(&library(), 100);
    assert!(all.len() <= 10);
    assert!(all.iter().all(|pair| pair.first != pair.second));
}

#[test]
fn an_empty_index_has_empty_tables() {
    let index = Index::new();
    let table = documents(&index).unwrap();
    assert_eq!(table.height(), 0);
    assert_eq!(folders(&table).unwrap().height(), 0);
    assert!(similar_pairs(&index, 3).is_empty());
}

#[test]
fn writes_csv_and_parquet() {
    let folder = tempfile::tempdir().unwrap();
    let mut table = documents(&library()).unwrap();

    let csv = folder.path().join("documents.csv");
    write_table(&mut table, &csv).unwrap();
    let text = fs::read_to_string(&csv).unwrap();
    assert!(text.starts_with("path,folder,title,words,terms,variety\n"));
    assert_eq!(text.lines().count(), 6);

    let parquet = folder.path().join("documents.parquet");
    write_table(&mut table, &parquet).unwrap();
    let loaded = ParquetReader::new(fs::File::open(&parquet).unwrap())
        .finish()
        .unwrap();
    assert!(loaded.equals_missing(&table));

    let wrong = folder.path().join("documents.txt");
    let error = write_table(&mut table, &wrong).unwrap_err();
    assert!(error.to_string().contains("should end in .csv or .parquet"));
    assert!(!wrong.exists());
}
