//! Lumen's error type.
use std::io;

use thiserror::Error;

use crate::query::ParseError;

/// Everything that can go wrong in a Lumen search.
#[derive(Debug, Error)]
pub enum LumenError {
    #[error("bad query")]
    Query(#[from] ParseError),
    #[error("cannot read {path}")]
    Read { path: String, source: io::Error },
    #[error("every file was empty")]
    NoDocuments,
    #[error("unknown format {name:?} (choose from {known})")]
    UnknownFormat { name: String, known: String },
    #[error("cannot write the results")]
    Write(#[source] io::Error),
    #[error("cannot save the index to {path}")]
    Save { path: String, source: io::Error },
    #[error("{path} is not a Lumen index")]
    Load {
        path: String,
        source: serde_json::Error,
    },
    #[error("{path} is index format {found}, and this Lumen reads format {expected}")]
    Format {
        path: String,
        found: u32,
        expected: u32,
    },
    #[error("{path} was built with the {saved} tokenizer; search it with that one")]
    Tokenizer { path: String, saved: String },
    #[error("the server failed")]
    Serve(#[source] io::Error),
    /// No subfolder of the folder to train a classifier on held a document.
    #[error("{folder} has no labelled documents (put them in one subfolder per label)")]
    NoExamples { folder: String },
    /// The statistics table couldn't be built or written. The cause comes from
    /// another crate, so it's kept as any error.
    #[error("cannot write statistics to {path}")]
    Stats {
        path: String,
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    /// An embedder failed: its model couldn't be downloaded or loaded, or it
    /// couldn't run.
    #[error("cannot compute embeddings with {embedder}")]
    Embed {
        embedder: String,
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    /// A configuration file couldn't be understood. The cause comes from the
    /// file format's own crate, or is a rule Lumen adds, so it's kept as any error.
    #[error("{path} is not a valid Lumen configuration")]
    Config {
        path: String,
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    /// The language model couldn't be reached, or didn't answer.
    #[error("cannot get an answer from the model")]
    Ask {
        source: Box<dyn std::error::Error + Send + Sync>,
    },
}

impl LumenError {
    /// The process exit code: 2 for a mistake in the command, 1 for anything else.
    pub fn exit_code(&self) -> i32 {
        match self {
            LumenError::Query(_)
            | LumenError::UnknownFormat { .. }
            | LumenError::Tokenizer { .. }
            | LumenError::NoExamples { .. }
            | LumenError::Config { .. } => 2,
            LumenError::Read { .. }
            | LumenError::NoDocuments
            | LumenError::Write(_)
            | LumenError::Save { .. }
            | LumenError::Load { .. }
            | LumenError::Format { .. }
            | LumenError::Serve(_)
            | LumenError::Stats { .. }
            | LumenError::Embed { .. }
            | LumenError::Ask { .. } => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::index_files;

    #[test]
    fn a_parse_error_is_the_source_of_a_query_error() {
        let error = LumenError::from(ParseError::UnclosedParen);
        assert_eq!(error.to_string(), "bad query");
        assert_eq!(
            error.source().map(|cause| cause.to_string()),
            Some(String::from("a '(' is never closed"))
        );
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn a_missing_file_is_a_read_error() {
        let error = index_files(&[String::from("no/such/file.txt")]).unwrap_err();
        let LumenError::Read { path, source } = &error else {
            panic!("expected a read error, got {error:?}");
        };
        assert_eq!(path, "no/such/file.txt");
        assert_eq!(source.kind(), io::ErrorKind::NotFound);
        assert_eq!(error.exit_code(), 1);
    }

    #[test]
    fn no_files_means_no_documents() {
        assert!(matches!(index_files(&[]), Err(LumenError::NoDocuments)));
    }
}
