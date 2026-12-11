//! The same tree, without smart pointers: nodes in a `Vec`, linked by index.

/// An index into the arena. A newtype, so it can't be mixed up with other numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
struct FolderId(usize);

#[derive(Debug)]
struct Folder {
    name: String,
    parent: Option<FolderId>,
    children: Vec<FolderId>,
}

/// Owns every folder. Links are plain indices, so there's nothing to count and
/// no cycle can leak.
#[derive(Default)]
struct Tree {
    folders: Vec<Folder>,
}

impl Tree {
    fn add(&mut self, name: &str, parent: Option<FolderId>) -> FolderId {
        let id = FolderId(self.folders.len());
        self.folders.push(Folder {
            name: name.to_string(),
            parent,
            children: Vec::new(),
        });
        if let Some(parent) = parent {
            self.folders[parent.0].children.push(id);
        }
        id
    }

    fn path(&self, id: FolderId) -> String {
        let folder = &self.folders[id.0];
        match folder.parent {
            Some(parent) => format!("{}/{}", self.path(parent), folder.name),
            None => folder.name.clone(),
        }
    }

    /// Renames a folder: one `&mut` to the tree, no `RefCell` needed.
    fn rename(&mut self, id: FolderId, name: &str) {
        self.folders[id.0].name = name.to_string();
    }

    /// Every folder under `id`, depth first.
    fn descendants(&self, id: FolderId) -> Vec<FolderId> {
        let mut found = Vec::new();
        // Children go on the stack last first, so the first child comes off first.
        let mut stack: Vec<FolderId> = self.folders[id.0].children.iter().rev().copied().collect();
        while let Some(next) = stack.pop() {
            found.push(next);
            stack.extend(self.folders[next.0].children.iter().rev());
        }
        found
    }
}

fn main() {
    let mut tree = Tree::default();
    let root = tree.add("books", None);
    let rust = tree.add("rust", Some(root));
    let notes = tree.add("notes", Some(rust));
    let drafts = tree.add("drafts", Some(root));

    println!("path: {}", tree.path(notes));
    tree.rename(rust, "rust-book");
    println!("after rename: {}", tree.path(notes));
    let below: Vec<String> = tree
        .descendants(root)
        .into_iter()
        .map(|id| tree.path(id))
        .collect();
    println!("under books: {below:?}");
    println!(
        "drafts is {:?}, with parent {:?}",
        drafts, tree.folders[drafts.0].parent
    );
}
