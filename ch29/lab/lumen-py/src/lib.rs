//! Lumen's search core as a Python module, written with PyO3.
//!
//! ```python
//! import lumen
//!
//! index = lumen.Index.from_paths(["library"])
//! for hit in index.search("fog AND harbour", top=3):
//!     print(hit.score, hit.path)
//! ```
//!
//! PyO3 writes the C functions Python's interpreter calls, converts arguments and
//! results between Python objects and Rust values, and turns `Err` into a raised
//! exception. None of the code below says `unsafe`.

use std::io::ErrorKind;
use std::path::PathBuf;

use lumen_core::{Count, DocId, LumenError as CoreError, Query, Words, store};
use pyo3::create_exception;
use pyo3::exceptions::{PyException, PyFileNotFoundError, PyIndexError, PyOSError, PyValueError};
use pyo3::prelude::*;

create_exception!(
    lumen,
    LumenError,
    PyException,
    "An error from Lumen that isn't a bad query or a file problem."
);

/// Turns a Lumen error into the Python exception a Python programmer would expect.
fn to_python(error: CoreError) -> PyErr {
    match error {
        // `ParseError` says what is wrong with the query; "bad query" alone doesn't.
        CoreError::Query(reason) => PyValueError::new_err(format!("bad query: {reason}")),
        CoreError::Read { path, source } if source.kind() == ErrorKind::NotFound => {
            PyFileNotFoundError::new_err(format!("cannot read {path}: {source}"))
        }
        CoreError::Read { path, source } => {
            PyOSError::new_err(format!("cannot read {path}: {source}"))
        }
        other => LumenError::new_err(other.to_string()),
    }
}

/// Python's paths may be any `os.PathLike`; Lumen's are UTF-8 strings.
fn to_string(path: PathBuf) -> PyResult<String> {
    path.into_os_string()
        .into_string()
        .map_err(|path| PyValueError::new_err(format!("{} is not UTF-8", path.display())))
}

/// One search result. Python sees read-only attributes.
#[pyclass(module = "lumen", frozen, get_all)]
pub struct Hit {
    id: usize,
    path: String,
    title: String,
    score: f64,
}

#[pymethods]
impl Hit {
    fn __repr__(&self) -> String {
        format!(
            "Hit(id={}, path={:?}, score={:?})",
            self.id, self.path, self.score
        )
    }
}

/// A document in an index, copied out for Python.
#[pyclass(module = "lumen", frozen, get_all)]
pub struct Document {
    id: usize,
    path: String,
    title: String,
    words: usize,
    text: String,
}

#[pymethods]
impl Document {
    fn __repr__(&self) -> String {
        format!(
            "Document(id={}, path={:?}, words={})",
            self.id, self.path, self.words
        )
    }
}

/// A Lumen index of words.
#[pyclass(name = "Index", module = "lumen")]
pub struct PyIndex {
    index: lumen_core::Index<Words>,
}

#[pymethods]
impl PyIndex {
    /// An empty index.
    #[new]
    fn new() -> Self {
        PyIndex {
            index: lumen_core::Index::new(),
        }
    }

    /// Indexes files and folders: every `.txt` and `.md` file in a folder.
    #[staticmethod]
    fn from_paths(py: Python<'_>, paths: Vec<PathBuf>) -> PyResult<Self> {
        let paths = paths
            .into_iter()
            .map(to_string)
            .collect::<PyResult<Vec<_>>>()?;
        // Reading and tokenizing take a while: let other Python threads run.
        let index = py
            .detach(|| lumen_core::index_files(&paths))
            .map_err(to_python)?;
        Ok(PyIndex { index })
    }

    /// Reads an index saved by `save`, or by `lumen --save` on the command line.
    #[staticmethod]
    fn load(py: Python<'_>, path: PathBuf) -> PyResult<Self> {
        let index = py.detach(|| store::load(&path, Words)).map_err(to_python)?;
        Ok(PyIndex { index })
    }

    /// Saves the index to a file.
    fn save(&self, py: Python<'_>, path: PathBuf) -> PyResult<()> {
        py.detach(|| store::save(&self.index, &path))
            .map_err(to_python)
    }

    /// Adds a document and returns its id.
    fn add(&mut self, path: &str, text: String) -> usize {
        self.index.add(path, text).0
    }

    /// The best matches for a query such as `"fog AND (harbour OR quay)"`.
    #[pyo3(signature = (query, top = 10))]
    fn search(&self, py: Python<'_>, query: &str, top: usize) -> PyResult<Vec<Hit>> {
        let query = Query::parse(query).map_err(|error| to_python(error.into()))?;
        let ranked = py.detach(|| query.ranked(&self.index, &Count));
        Ok(ranked
            .into_iter()
            .take(top)
            .filter_map(|(id, score)| {
                let document = self.index.document(id)?;
                Some(Hit {
                    id: id.0,
                    path: document.path().to_owned(),
                    title: document.title().to_owned(),
                    score,
                })
            })
            .collect())
    }

    /// The document with this id. Raises `IndexError` if there isn't one.
    fn document(&self, id: usize) -> PyResult<Document> {
        let document = self
            .index
            .document(DocId(id))
            .ok_or_else(|| PyIndexError::new_err(format!("no document with id {id}")))?;
        Ok(Document {
            id,
            path: document.path().to_owned(),
            title: document.title().to_owned(),
            words: document.word_count(),
            text: document.text().to_owned(),
        })
    }

    fn __len__(&self) -> usize {
        self.index.len()
    }

    fn __repr__(&self) -> String {
        format!(
            "Index({} documents, {} terms)",
            self.index.len(),
            self.index.term_count()
        )
    }
}

/// The module Python imports as `lumen`.
#[pymodule]
mod lumen {
    #[pymodule_export]
    use super::{Document, Hit, LumenError, PyIndex};

    use pyo3::prelude::*;

    #[pymodule_init]
    fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
        module.add("__version__", env!("CARGO_PKG_VERSION"))
    }
}
