//! A small library written to be published: every public item is documented,
//! the examples in the documentation run as tests, and the types can grow
//! without breaking the programs that use them.
#![warn(missing_docs)]

use std::fmt;

/// How text is turned into vectors.
///
/// More embedders will be added, so the enum is `#[non_exhaustive]`: code
/// outside this crate must handle the case it doesn't know with `_`, and a new
/// variant is not a breaking change.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Embedding {
    /// Feature hashing: fast, the same on every machine, and needs no model.
    Hashing,
    /// The MiniLM sentence model, which captures meaning but must be downloaded.
    MiniLm,
}

impl Embedding {
    /// The embedder with this name, as written in a configuration file.
    ///
    /// # Examples
    ///
    /// ```
    /// use ch33_api::Embedding;
    ///
    /// assert_eq!(Embedding::from_name("minilm"), Some(Embedding::MiniLm));
    /// assert_eq!(Embedding::from_name("MiniLM"), None);
    /// ```
    pub fn from_name(name: &str) -> Option<Embedding> {
        match name {
            "hashing" => Some(Embedding::Hashing),
            "minilm" => Some(Embedding::MiniLm),
            _ => None,
        }
    }

    /// The name [`Embedding::from_name`] accepts.
    pub fn name(self) -> &'static str {
        match self {
            Embedding::Hashing => "hashing",
            Embedding::MiniLm => "minilm",
        }
    }
}

/// A version number: major, minor and patch.
///
/// The struct is `#[non_exhaustive]`, so it can gain a field, such as a
/// pre-release label, in a minor release. Code outside this crate can read the
/// fields but must build a `Version` with [`Version::new`] or
/// [`Version::parse`].
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    /// Raised for changes that can break the programs that use the crate.
    pub major: u64,
    /// Raised for additions that break nothing.
    pub minor: u64,
    /// Raised for fixes.
    pub patch: u64,
}

impl Version {
    /// A version from its three numbers.
    pub fn new(major: u64, minor: u64, patch: u64) -> Version {
        Version {
            major,
            minor,
            patch,
        }
    }

    /// Reads a version written as `MAJOR.MINOR.PATCH`, with an optional `v`
    /// in front, as release tags often have.
    ///
    /// # Examples
    ///
    /// ```
    /// use ch33_api::Version;
    ///
    /// let version = Version::parse("v1.4.0").unwrap();
    /// assert_eq!(version, Version::new(1, 4, 0));
    /// assert!(version > Version::parse("1.3.9").unwrap());
    /// assert_eq!(Version::parse("1.4"), None);
    /// ```
    pub fn parse(text: &str) -> Option<Version> {
        let text = text.strip_prefix('v').unwrap_or(text);
        let mut numbers = text.split('.').map(|part| part.parse::<u64>().ok());
        let version = Version::new(numbers.next()??, numbers.next()??, numbers.next()??);
        match numbers.next() {
            None => Some(version),
            Some(_) => None,
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for embedding in [Embedding::Hashing, Embedding::MiniLm] {
            assert_eq!(Embedding::from_name(embedding.name()), Some(embedding));
        }
    }

    #[test]
    fn versions_compare_by_number_not_text() {
        let older = Version::parse("1.9.0").unwrap();
        let newer = Version::parse("1.10.0").unwrap();
        assert!(newer > older);
        assert!("1.10.0" < "1.9.0");
        assert_eq!(newer.to_string(), "1.10.0");
        assert_eq!(Version::parse("1.2.3.4"), None);
        assert_eq!(Version::parse("1.x.3"), None);
    }
}
