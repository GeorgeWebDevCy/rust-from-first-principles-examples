//! A tree with parent links: `Rc` down, `Weak` up. And a cycle that leaks.
use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Folder {
    name: String,
    parent: RefCell<Weak<Folder>>,
    children: RefCell<Vec<Rc<Folder>>>,
}

impl Folder {
    fn new(name: &str) -> Rc<Folder> {
        Rc::new(Folder {
            name: name.to_string(),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    /// Makes `child` a child of `parent`.
    fn adopt(parent: &Rc<Folder>, child: Rc<Folder>) {
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(child);
    }

    /// The folder's path from the root, following parent links upward.
    fn path(&self) -> String {
        match self.parent.borrow().upgrade() {
            Some(parent) => format!("{}/{}", parent.path(), self.name),
            None => self.name.clone(),
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        println!("dropping {}", self.name);
    }
}

/// A node that holds strong references both ways, which never get dropped.
struct Leaky {
    name: &'static str,
    other: RefCell<Option<Rc<Leaky>>>,
}

impl Drop for Leaky {
    fn drop(&mut self) {
        println!("dropping {}", self.name);
    }
}

fn main() {
    let root = Folder::new("books");
    let rust = Folder::new("rust");
    let notes = Folder::new("notes");
    Folder::adopt(&root, Rc::clone(&rust));
    Folder::adopt(&rust, Rc::clone(&notes));

    println!("path: {}", notes.path());
    println!(
        "rust: {} strong, {} weak",
        Rc::strong_count(&rust),
        Rc::weak_count(&rust)
    );

    // Children are owned through `root`, so they live as long as it does.
    drop(rust);
    drop(notes);
    println!("children of books: {}", root.children.borrow().len());
    drop(root);
    println!("tree dropped");

    // Two strong references to each other: neither count ever reaches zero.
    let a = Rc::new(Leaky {
        name: "a",
        other: RefCell::new(None),
    });
    let b = Rc::new(Leaky {
        name: "b",
        other: RefCell::new(Some(Rc::clone(&a))),
    });
    *a.other.borrow_mut() = Some(Rc::clone(&b));
    println!(
        "a: {} strong, b: {} strong",
        Rc::strong_count(&a),
        Rc::strong_count(&b)
    );
    drop(a);
    drop(b);
    println!("end of main: a and b were never dropped");
}
