//! Chapter 20 exercises: solutions, checked by the tests at the bottom.
use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

// Exercise 1: counting.

/// Lines, words and bytes, as the Unix `wc` command counts them.
#[derive(Debug, PartialEq, Default)]
pub struct Counts {
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
}

/// Counts what `input` holds. A last line without a newline still counts as a line.
pub fn count(mut input: impl BufRead) -> io::Result<Counts> {
    let mut counts = Counts::default();
    let mut line = String::new();
    while input.read_line(&mut line)? > 0 {
        counts.lines += 1;
        counts.words += line.split_whitespace().count();
        counts.bytes += line.len();
        line.clear();
    }
    Ok(counts)
}

// Exercise 2: the last lines.

/// The last `n` lines of `input`, keeping no more than `n` in memory.
pub fn tail(input: impl BufRead, n: usize) -> io::Result<Vec<String>> {
    let mut last = VecDeque::with_capacity(n + 1);
    for line in input.lines() {
        last.push_back(line?);
        if last.len() > n {
            last.pop_front();
        }
    }
    Ok(last.into())
}

// Exercise 3: searching.

/// Writes each line of `input` that contains `pattern` to `output`, prefixed with its
/// line number, and returns how many lines matched.
pub fn grep(input: impl BufRead, pattern: &str, mut output: impl Write) -> io::Result<usize> {
    let mut matched = 0;
    for (index, line) in input.lines().enumerate() {
        let line = line?;
        if line.contains(pattern) {
            writeln!(output, "{}:{line}", index + 1)?;
            matched += 1;
        }
    }
    Ok(matched)
}

// Exercise 4: finding files.

/// Every file under `folder`, at any depth, with the extension `extension`, sorted.
/// Folders whose names start with "." are skipped.
pub fn find_files(folder: &Path, extension: &str) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            if !entry.file_name().to_string_lossy().starts_with('.') {
                found.extend(find_files(&path, extension)?);
            }
        } else if path.extension().is_some_and(|e| e == extension) {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

// Exercise 5: a reading list.

/// A book on a reading list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Book {
    pub title: String,
    pub author: String,
    #[serde(default)]
    pub finished: bool,
}

/// Loads a reading list from a JSON file, or returns an empty list if the file
/// doesn't exist yet. Any other failure is an error, with the path in its message.
pub fn load_list(path: &Path) -> Result<Vec<Book>, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))
}

// Exercise 6: saving safely.

/// Writes `contents` to `path` so that the file holds either its old contents or the
/// new ones, never a mixture, even if the program stops halfway: the data is written
/// to a temporary file in the same folder, flushed to the disk, then renamed over the
/// original.
pub fn save_atomically(path: &Path, contents: &[u8]) -> io::Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))?;
    let mut temporary_name = name.to_os_string();
    temporary_name.push(".tmp");
    let temporary = folder.join(temporary_name);

    let mut file = File::create(&temporary)?;
    let result = file.write_all(contents).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = result {
        let _ = fs::remove_file(&temporary); // the write's error matters more
        return Err(error);
    }
    fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn counts_like_wc() {
        let counts = count(Cursor::new("fog over\nthe harbour\nships")).unwrap();
        assert_eq!(
            counts,
            Counts {
                lines: 3,
                words: 5,
                bytes: 26
            }
        );
        assert_eq!(count(Cursor::new("")).unwrap(), Counts::default());
    }

    #[test]
    fn keeps_the_last_lines() {
        let text = "one\ntwo\nthree\nfour\n";
        assert_eq!(tail(Cursor::new(text), 2).unwrap(), ["three", "four"]);
        assert_eq!(tail(Cursor::new(text), 9).unwrap().len(), 4);
        assert!(tail(Cursor::new(text), 0).unwrap().is_empty());
    }

    #[test]
    fn greps_with_line_numbers() {
        let mut out = Vec::new();
        let matched = grep(Cursor::new("fog\nships\nmore fog\n"), "fog", &mut out).unwrap();
        assert_eq!(matched, 2);
        assert_eq!(String::from_utf8(out).unwrap(), "1:fog\n3:more fog\n");
    }

    #[test]
    fn finds_files_in_a_tree() {
        let root = tempfile::tempdir().unwrap();
        for file in ["b.txt", "a/c.txt", "a/d.md", ".git/e.txt", "a/f/g.txt"] {
            let path = root.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "x").unwrap();
        }
        let found: Vec<PathBuf> = find_files(root.path(), "txt")
            .unwrap()
            .into_iter()
            .map(|p| p.strip_prefix(root.path()).unwrap().to_path_buf())
            .collect();
        let expected: Vec<PathBuf> = ["a/c.txt", "a/f/g.txt", "b.txt"]
            .iter()
            .map(|p| p.split('/').collect())
            .collect();
        assert_eq!(found, expected);
    }

    #[test]
    fn loads_reading_lists() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("list.json");
        assert_eq!(load_list(&path).unwrap(), []);
        fs::write(
            &path,
            r#"[{"title": "Moby-Dick", "author": "Herman Melville", "finished": true},
                {"title": "Middlemarch", "author": "George Eliot"}]"#,
        )
        .unwrap();
        let list = load_list(&path).unwrap();
        assert_eq!(list.len(), 2);
        assert!(list[0].finished && !list[1].finished);
        fs::write(&path, "[{\"title\": 1}]").unwrap();
        let error = load_list(&path).unwrap_err();
        assert!(
            error.contains("list.json") && error.contains("invalid type"),
            "{error}"
        );
    }

    #[test]
    fn saves_atomically() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        save_atomically(&path, b"first").unwrap();
        save_atomically(&path, b"second").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "second");
        let names: Vec<_> = fs::read_dir(folder.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, ["settings.json"]);
    }
}
