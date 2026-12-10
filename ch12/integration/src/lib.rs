//! Chapter 12: a small library tested from the outside, in `tests/`.

/// Turns a title into a URL-friendly slug: lower-case words joined by hyphens.
pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    for word in title.split(|c: char| !c.is_alphanumeric()) {
        if word.is_empty() {
            continue;
        }
        if !slug.is_empty() {
            slug.push('-');
        }
        slug.push_str(&word.to_lowercase());
    }
    slug
}

/// A shelf of books, kept in title order.
#[derive(Debug, Default)]
pub struct Shelf {
    titles: Vec<String>,
}

impl Shelf {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a title, keeping the shelf sorted. Returns `false` if it was already there.
    pub fn add(&mut self, title: &str) -> bool {
        match self.titles.binary_search_by(|t| t.as_str().cmp(title)) {
            Ok(_) => false,
            Err(position) => {
                self.titles.insert(position, title.to_string());
                true
            }
        }
    }

    pub fn titles(&self) -> &[String] {
        &self.titles
    }

    pub fn len(&self) -> usize {
        self.titles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.titles.is_empty()
    }
}
