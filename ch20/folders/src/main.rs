//! Paths, and walking a tree of folders.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Every file under `folder` whose extension is `extension`, in sorted order.
fn files_with_extension(folder: &Path, extension: &str) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut entries: Vec<fs::DirEntry> = fs::read_dir(folder)?.collect::<io::Result<_>>()?;
    // `read_dir` returns entries in whatever order the file system keeps them.
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            found.extend(files_with_extension(&path, extension)?);
        } else if path.extension().is_some_and(|e| e == extension) {
            found.push(path);
        }
    }
    Ok(found)
}

fn main() -> io::Result<()> {
    // Building and taking apart paths. Nothing here touches the disk.
    let path = Path::new("books/rust/ch20.md");
    println!("parent: {:?}", path.parent());
    println!("file_stem: {:?}", path.file_stem());
    println!(
        "with_extension: {:?}",
        path.with_extension("html").file_name()
    );
    let parts: Vec<String> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    println!("components: {parts:?}");
    println!("is_absolute: {}", path.is_absolute());

    // A small tree to walk.
    let root = std::env::temp_dir().join(format!("ch20-folders-{}", std::process::id()));
    for file in [
        "a.txt",
        "notes/b.txt",
        "notes/old/c.txt",
        "notes/d.md",
        "e.md",
    ] {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(&path, file)?;
    }
    for path in files_with_extension(&root, "txt")? {
        // Show each path relative to the root, with `/` on every system.
        let relative = path.strip_prefix(&root).unwrap();
        let shown: Vec<String> = relative
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        println!("found {}", shown.join("/"));
    }
    fs::remove_dir_all(&root)?;
    Ok(())
}
