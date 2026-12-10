//! Lab 10: Lumen's errors.
use std::error::Error;
use std::fmt;
use std::fs;
use std::io;

use lumen_index::Index;
use lumen_query::{ParseError, Query};

/// Everything that can go wrong in a Lumen run.
#[derive(Debug)]
pub enum LumenError {
    Usage,
    Query(ParseError),
    Read { path: String, source: io::Error },
    NoDocuments,
}

impl fmt::Display for LumenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LumenError::Usage => write!(f, "usage: lumen <query> <file>..."),
            LumenError::Query(error) => write!(f, "bad query: {}", error.message()),
            LumenError::Read { path, .. } => write!(f, "cannot read {path}"),
            LumenError::NoDocuments => write!(f, "every file was empty"),
        }
    }
}

impl Error for LumenError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LumenError::Read { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<ParseError> for LumenError {
    fn from(error: ParseError) -> Self {
        LumenError::Query(error)
    }
}

impl LumenError {
    /// The process exit code: 2 for mistakes in the command, 1 for everything else.
    pub fn exit_code(&self) -> i32 {
        match self {
            LumenError::Usage | LumenError::Query(_) => 2,
            LumenError::Read { .. } | LumenError::NoDocuments => 1,
        }
    }
}

/// The error and each of its causes, joined with ": ".
pub fn report(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut current = error.source();
    while let Some(cause) = current {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        current = cause.source();
    }
    text
}

/// Reads one file into the index.
pub fn add_file(index: &mut Index, path: &str) -> Result<(), LumenError> {
    let text = fs::read_to_string(path).map_err(|source| LumenError::Read {
        path: path.to_string(),
        source,
    })?;
    if !text.trim().is_empty() {
        index.add(path, text);
    }
    Ok(())
}

/// Runs a search and returns the lines to print.
pub fn run(args: &[String]) -> Result<Vec<String>, LumenError> {
    let [query, paths @ ..] = args else {
        return Err(LumenError::Usage);
    };
    if paths.is_empty() {
        return Err(LumenError::Usage);
    }
    let query = Query::parse(query)?;
    let mut index = Index::new();
    for path in paths {
        add_file(&mut index, path)?;
    }
    if index.is_empty() {
        return Err(LumenError::NoDocuments);
    }
    let mut lines = vec![format!("query: {}", query.to_text())];
    let found = query.run(&index);
    for id in &found {
        if let Some(document) = index.document(*id) {
            lines.push(format!("  {}: {}", document.path(), document.title()));
        }
    }
    lines.push(format!(
        "{} of {} documents match",
        found.len(),
        index.len()
    ));
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn usage_errors() {
        assert!(matches!(run(&args(&[])), Err(LumenError::Usage)));
        assert!(matches!(run(&args(&["fog"])), Err(LumenError::Usage)));
        assert_eq!(LumenError::Usage.exit_code(), 2);
    }

    #[test]
    fn query_errors_convert_with_question_mark() {
        let error = run(&args(&["fog AND", "x.txt"])).unwrap_err();
        assert!(matches!(
            error,
            LumenError::Query(ParseError::UnexpectedEnd)
        ));
        assert_eq!(error.to_string(), "bad query: the query ends too early");
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn read_errors_keep_their_cause() {
        let error = run(&args(&["fog", "no/such/file.txt"])).unwrap_err();
        let LumenError::Read { path, source } = &error else {
            panic!("expected a read error, got {error:?}");
        };
        assert_eq!(path, "no/such/file.txt");
        assert_eq!(source.kind(), io::ErrorKind::NotFound);
        assert!(error.source().is_some());
        assert!(report(&error).starts_with("cannot read no/such/file.txt: "));
        assert_eq!(error.exit_code(), 1);
    }
}
