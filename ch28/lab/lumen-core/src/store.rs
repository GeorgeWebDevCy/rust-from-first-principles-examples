//! Saving an index to a file and loading it again, as JSON.
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{Index, LumenError, Tokenizer};

/// The version of the file layout. Change it whenever saved indexes would no longer
/// load correctly, so that old files are rejected with a clear message.
pub const FORMAT: u32 = 1;

/// What's written: the index, and what's needed to check it on loading.
///
/// The derive would require `T: Serialize`, because a field mentions `T`. The
/// tokenizer is never written, so `bound` replaces that requirement with none.
#[derive(Serialize)]
#[serde(bound(serialize = ""))]
struct Saving<'a, T> {
    format: u32,
    tokenizer: &'a str,
    index: &'a Index<T>,
}

/// What's read back, once the format has been checked.
#[derive(Deserialize)]
#[serde(bound(deserialize = "T: Default"))]
struct Saved<T> {
    tokenizer: String,
    index: Index<T>,
}

/// Just the header, read first, so a file in another format is rejected with a
/// message about its format rather than about a missing field.
#[derive(Deserialize)]
struct Header {
    format: u32,
}

/// Saves `index` to `path`. The file is written next to its final place and renamed
/// over it only once complete, so a crash never leaves half an index behind.
///
/// ```
/// use lumen_core::{Index, Words, store};
///
/// let folder = tempfile::tempdir()?;
/// let path = folder.path().join("index.json");
/// let mut index = Index::new();
/// index.add("a.txt", String::from("Fog over the harbour."));
/// store::save(&index, &path)?;
///
/// let loaded: Index = store::load(&path, Words)?;
/// assert_eq!(loaded.search("FOG").len(), 1);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn save<T: Tokenizer>(index: &Index<T>, path: &Path) -> Result<(), LumenError> {
    let save_error = |source| LumenError::Save {
        path: path.display().to_string(),
        source,
    };
    let mut temporary = path.as_os_str().to_os_string();
    temporary.push(".tmp");
    let temporary = Path::new(&temporary);

    let mut out = BufWriter::new(File::create(temporary).map_err(save_error)?);
    let saving = Saving {
        format: FORMAT,
        tokenizer: index.tokenizer().name(),
        index,
    };
    let written = serde_json::to_writer(&mut out, &saving)
        .map_err(std::io::Error::from)
        .and_then(|()| out.flush())
        .and_then(|()| out.get_ref().sync_all());
    drop(out);
    if let Err(source) = written {
        let _ = fs::remove_file(temporary); // the write's error is the one to report
        return Err(save_error(source));
    }
    fs::rename(temporary, path).map_err(save_error)
}

/// Loads an index saved by [`save`], to be searched with `tokenizer`, which must be
/// the kind that built it: terms made by one tokenizer can't be found with another.
pub fn load<T: Tokenizer + Default>(path: &Path, tokenizer: T) -> Result<Index<T>, LumenError> {
    let shown = || path.display().to_string();
    let text = fs::read_to_string(path).map_err(|source| LumenError::Read {
        path: shown(),
        source,
    })?;
    let load_error = |source| LumenError::Load {
        path: shown(),
        source,
    };
    let header: Header = serde_json::from_str(&text).map_err(load_error)?;
    if header.format != FORMAT {
        return Err(LumenError::Format {
            path: shown(),
            found: header.format,
            expected: FORMAT,
        });
    }
    let saved: Saved<T> = serde_json::from_str(&text).map_err(load_error)?;
    if saved.tokenizer != tokenizer.name() {
        return Err(LumenError::Tokenizer {
            path: shown(),
            saved: saved.tokenizer,
        });
    }
    Ok(saved.index.searched_with(tokenizer))
}
