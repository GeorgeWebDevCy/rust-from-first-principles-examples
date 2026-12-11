//! Grouping matches by folder: a tree kept in one `Vec`, linked by index.
//!
//! Each folder knows its parent and its children, so the tree can be walked both
//! ways. With `Rc` and `Weak` that would take a `RefCell` in every node; here the
//! links are plain indices into the `Vec`, which owns every folder.
use std::io::{self, Write};

use crate::output::{OutputFormat, Report};

/// A folder's position in a [`FolderTree`]. Use it only with the tree that gave it out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FolderId(usize);

#[derive(Debug)]
struct Folder {
    name: String,
    parent: Option<FolderId>,
    /// Kept sorted by name.
    children: Vec<FolderId>,
    /// Matching documents directly in this folder.
    matches: usize,
    /// The sum of their scores.
    score: f64,
}

/// The folders that matching documents are in, with how many matched in each.
///
/// ```
/// use lumen_core::folders::FolderTree;
///
/// let mut tree = FolderTree::new();
/// tree.add("books/rust/ch21.md", 2.0);
/// tree.add("books/rust/ch22.md", 1.0);
/// tree.add("books/poems.txt", 0.5);
/// let rust = tree.find("books/rust").unwrap();
/// assert_eq!(tree.matches(rust), 2);
/// assert_eq!(tree.matches(tree.root()), 3);
/// assert_eq!(tree.path(rust), "books/rust");
/// ```
#[derive(Debug)]
pub struct FolderTree {
    /// `folders[0]` is the root: the folder that relative paths start from.
    folders: Vec<Folder>,
}

impl Default for FolderTree {
    fn default() -> Self {
        FolderTree::new()
    }
}

impl FolderTree {
    /// A tree with only its root, which has no name.
    pub fn new() -> FolderTree {
        FolderTree {
            folders: vec![Folder {
                name: String::new(),
                parent: None,
                children: Vec::new(),
                matches: 0,
                score: 0.0,
            }],
        }
    }

    pub fn root(&self) -> FolderId {
        FolderId(0)
    }

    /// Counts a matching document at `path`, adding any folders it's in. Paths may
    /// use "/" or "\" between their parts.
    pub fn add(&mut self, path: &str, score: f64) {
        let mut parts: Vec<&str> = path.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
        parts.pop(); // the file's own name
        let mut folder = self.root();
        for name in parts {
            folder = self.child(folder, name);
        }
        let folder = &mut self.folders[folder.0];
        folder.matches += 1;
        folder.score += score;
    }

    /// The child of `parent` called `name`, added if it isn't there yet.
    fn child(&mut self, parent: FolderId, name: &str) -> FolderId {
        // Find the place first, with shared borrows only; then change the tree.
        let found = self.folders[parent.0]
            .children
            .binary_search_by(|&child| self.folders[child.0].name.as_str().cmp(name));
        match found {
            Ok(position) => self.folders[parent.0].children[position],
            Err(position) => {
                let id = FolderId(self.folders.len());
                self.folders.push(Folder {
                    name: name.to_string(),
                    parent: Some(parent),
                    children: Vec::new(),
                    matches: 0,
                    score: 0.0,
                });
                self.folders[parent.0].children.insert(position, id);
                id
            }
        }
    }

    /// The folder at `path`, if any matching document is in it or below it.
    pub fn find(&self, path: &str) -> Option<FolderId> {
        let mut folder = self.root();
        for name in path.split(['/', '\\']).filter(|p| !p.is_empty()) {
            let children = &self.folders[folder.0].children;
            let position = children
                .binary_search_by(|&child| self.folders[child.0].name.as_str().cmp(name))
                .ok()?;
            folder = children[position];
        }
        Some(folder)
    }

    pub fn name(&self, id: FolderId) -> &str {
        &self.folders[id.0].name
    }

    pub fn parent(&self, id: FolderId) -> Option<FolderId> {
        self.folders[id.0].parent
    }

    /// The subfolders of `id`, in order of name.
    pub fn children(&self, id: FolderId) -> &[FolderId] {
        &self.folders[id.0].children
    }

    /// The folder's path, found by following parent links up to the root.
    pub fn path(&self, id: FolderId) -> String {
        let mut names = Vec::new();
        let mut current = Some(id);
        while let Some(folder) = current {
            names.push(self.name(folder));
            current = self.parent(folder);
        }
        names.pop(); // the root has no name
        names.reverse();
        names.join("/")
    }

    /// Matching documents in this folder and every folder below it.
    pub fn matches(&self, id: FolderId) -> usize {
        let below: usize = self.children(id).iter().map(|&c| self.matches(c)).sum();
        self.folders[id.0].matches + below
    }

    /// The total score of the documents [`matches`](Self::matches) counts.
    pub fn score(&self, id: FolderId) -> f64 {
        let below: f64 = self.children(id).iter().map(|&c| self.score(c)).sum();
        self.folders[id.0].score + below
    }

    /// Every folder below the root with its depth, parents before their children
    /// and folders that share a parent in order of name.
    pub fn walk(&self) -> Vec<(FolderId, usize)> {
        let mut found = Vec::new();
        let mut stack: Vec<(FolderId, usize)> = self
            .children(self.root())
            .iter()
            .rev()
            .map(|&c| (c, 0))
            .collect();
        while let Some((folder, depth)) = stack.pop() {
            found.push((folder, depth));
            stack.extend(self.children(folder).iter().rev().map(|&c| (c, depth + 1)));
        }
        found
    }
}

/// The matches counted by folder, as an indented tree.
pub struct Folders;

impl OutputFormat for Folders {
    fn name(&self) -> &str {
        "folders"
    }

    fn write(&self, report: &Report, out: &mut dyn Write) -> io::Result<()> {
        let mut tree = FolderTree::new();
        for hit in &report.hits {
            tree.add(hit.path, hit.score);
        }
        writeln!(
            out,
            "query: {} (ranked by {})",
            report.query, report.ranking
        )?;
        let root = &tree.folders[tree.root().0];
        if root.matches > 0 {
            // Documents given without a folder: only those, not the whole tree.
            write_line(out, ".", 0, root.matches, root.score)?;
        }
        for (folder, depth) in tree.walk() {
            let (count, score) = (tree.matches(folder), tree.score(folder));
            write_line(out, tree.name(folder), depth, count, score)?;
        }
        writeln!(
            out,
            "{} of {} documents match",
            report.hits.len(),
            report.searched
        )
    }
}

fn write_line(
    out: &mut dyn Write,
    name: &str,
    depth: usize,
    count: usize,
    score: f64,
) -> io::Result<()> {
    let noun = if count == 1 { "match" } else { "matches" };
    let indent = "  ".repeat(depth);
    writeln!(out, "  {score:6.2}  {indent}{name}/ ({count} {noun})")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::Hit;

    fn tree(paths: &[&str]) -> FolderTree {
        let mut tree = FolderTree::new();
        for path in paths {
            tree.add(path, 1.0);
        }
        tree
    }

    #[test]
    fn folders_are_shared_and_sorted() {
        let tree = tree(&["b/x.txt", "a/z/y.txt", "a/w.txt", "b/v.txt"]);
        let names: Vec<(String, usize)> = tree
            .walk()
            .into_iter()
            .map(|(id, depth)| (tree.path(id), depth))
            .collect();
        assert_eq!(
            names,
            [
                ("a".to_string(), 0),
                ("a/z".to_string(), 1),
                ("b".to_string(), 0)
            ]
        );
        let a = tree.find("a").unwrap();
        assert_eq!((tree.matches(a), tree.score(a)), (2, 2.0));
        assert_eq!(tree.matches(tree.root()), 4);
    }

    #[test]
    fn parents_lead_back_to_the_root() {
        let tree = tree(&["one/two/three/file.md"]);
        let three = tree.find("one/two/three").unwrap();
        let two = tree.parent(three).unwrap();
        assert_eq!(tree.name(two), "two");
        assert_eq!(tree.parent(tree.parent(two).unwrap()), Some(tree.root()));
        assert_eq!(tree.find("one/two/four"), None);
    }

    #[test]
    fn separators_and_empty_parts_are_ignored() {
        let tree = tree(&["/data\\notes//a.txt", "data/notes/b.txt", "top.txt"]);
        let notes = tree.find("data/notes").unwrap();
        assert_eq!(tree.matches(notes), 2);
        assert_eq!(tree.folders[0].matches, 1, "top.txt has no folder");
    }

    #[test]
    fn the_format_prints_a_tree() {
        let hits = ["a/b/c.txt", "a/d.txt", "e.txt"].map(|path| Hit {
            path,
            title: "",
            score: 1.5,
        });
        let report = Report {
            query: "fog".to_string(),
            ranking: "count",
            hits: hits.to_vec(),
            searched: 4,
        };
        let mut out = Vec::new();
        Folders.write(&report, &mut out).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "query: fog (ranked by count)\n\
             \x20   1.50  ./ (1 match)\n\
             \x20   3.00  a/ (2 matches)\n\
             \x20   1.50    b/ (1 match)\n\
             3 of 4 documents match\n"
        );
    }
}
