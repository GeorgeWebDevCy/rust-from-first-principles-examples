//! Finding the text files in a tree of folders.
use std::fs;

use crate::LumenError;

/// The extensions of the files Lumen indexes when it's given a folder.
pub const EXTENSIONS: [&str; 2] = ["txt", "md"];

/// The paths of every `.txt` and `.md` file under `folder`, at any depth, in sorted
/// order. Files and folders whose names start with "." are left out, which skips
/// `.git` and similar folders. Paths are built with "/", which every system accepts,
/// so they print the same everywhere.
pub fn text_files(folder: &str) -> Result<Vec<String>, LumenError> {
    let mut found = Vec::new();
    walk(folder.trim_end_matches(['/', '\\']), &mut found)?;
    Ok(found)
}

fn walk(folder: &str, found: &mut Vec<String>) -> Result<(), LumenError> {
    let read_error = |source| LumenError::Read {
        path: folder.to_string(),
        source,
    };
    let mut entries = Vec::new();
    for entry in fs::read_dir(folder).map_err(read_error)? {
        entries.push(entry.map_err(read_error)?);
    }
    // `read_dir` returns entries in whatever order the file system keeps them.
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name();
        // A name that isn't Unicode can't be shown or searched for by name: skip it.
        let Some(name) = name.to_str() else { continue };
        if name.starts_with('.') {
            continue;
        }
        let path = format!("{folder}/{name}");
        if entry.file_type().map_err(read_error)?.is_dir() {
            walk(&path, found)?;
        } else if let Some((_, extension)) = name.rsplit_once('.')
            && EXTENSIONS.contains(&extension)
        {
            found.push(path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_text_files_in_order() {
        let root = tempfile::tempdir().unwrap();
        for file in ["b.txt", "a/c.md", "a/d.rs", ".git/e.txt", "a/f/g.txt", "h"] {
            let path = root.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "x").unwrap();
        }
        let base = root.path().to_str().unwrap();
        let found: Vec<String> = text_files(base)
            .unwrap()
            .into_iter()
            .map(|path| path[base.len()..].to_string())
            .collect();
        assert_eq!(found, ["/a/c.md", "/a/f/g.txt", "/b.txt"]);
    }

    #[test]
    fn a_missing_folder_is_a_read_error() {
        let error = text_files("no/such/folder").unwrap_err();
        assert!(matches!(error, LumenError::Read { path, .. } if path == "no/such/folder"));
    }
}
