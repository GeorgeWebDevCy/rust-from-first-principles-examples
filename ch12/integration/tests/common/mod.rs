//! Helpers shared by the integration tests. As a folder with `mod.rs`, this isn't
//! compiled as a test of its own.
use ch12_integration::Shelf;

pub fn sample_shelf() -> Shelf {
    let mut shelf = Shelf::new();
    for title in ["The Weight of Borrowed Stars", "Root Access", "Lighthouse"] {
        shelf.add(title);
    }
    shelf
}
