//! Implementing `Iterator` and `IntoIterator` for your own types, and quick
//! iterators from `from_fn` and `successors`.
use std::iter;

/// The Collatz sequence from `start`: halve even numbers, triple odd ones and
/// add one, until reaching 1.
struct Collatz {
    next: Option<u64>,
}

fn collatz(start: u64) -> Collatz {
    Collatz { next: Some(start) }
}

impl Iterator for Collatz {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let current = self.next?;
        self.next = match current {
            1 => None,
            n if n.is_multiple_of(2) => Some(n / 2),
            n => Some(3 * n + 1),
        };
        Some(current)
    }
}

/// A playlist that can be iterated over, by reference or by value.
struct Playlist {
    songs: Vec<String>,
}

impl Playlist {
    /// Borrowing iteration, by convention a method called `iter`.
    fn iter(&self) -> std::slice::Iter<'_, String> {
        self.songs.iter()
    }
}

/// `for song in &playlist`
impl<'a> IntoIterator for &'a Playlist {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.songs.iter()
    }
}

/// `for song in playlist`, consuming it.
impl IntoIterator for Playlist {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.songs.into_iter()
    }
}

/// `collect()` into a `Playlist`.
impl FromIterator<String> for Playlist {
    fn from_iter<I: IntoIterator<Item = String>>(items: I) -> Playlist {
        Playlist {
            songs: items.into_iter().collect(),
        }
    }
}

fn main() {
    let steps: Vec<u64> = collatz(6).collect();
    println!("collatz(6): {steps:?}");
    // Every adapter works on it, because it implements `Iterator`.
    let longest = (1..30).max_by_key(|&n| collatz(n).count()).unwrap();
    println!(
        "longest below 30 starts at {longest}: {} numbers",
        collatz(longest).count()
    );

    let playlist: Playlist = ["Fog", "Harbour Lights", "Gulls"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    for song in &playlist {
        print!("{song}; ");
    }
    println!(
        "{} songs, first {:?}",
        playlist.iter().count(),
        playlist.iter().next()
    );
    let shouted: Vec<String> = playlist.into_iter().map(|s| s.to_uppercase()).collect();
    println!("{shouted:?}");

    // `from_fn` turns a closure into an iterator; `None` ends it.
    let mut countdown = 3;
    let launch: Vec<String> = iter::from_fn(|| {
        if countdown == 0 {
            return None;
        }
        countdown -= 1;
        Some(format!("T-{}", countdown + 1))
    })
    .collect();
    println!("{launch:?}");

    // `successors` computes each item from the one before.
    let powers: Vec<u32> = iter::successors(Some(1u32), |&n| n.checked_mul(10)).collect();
    println!(
        "{} powers of ten fit in a u32, the last {}",
        powers.len(),
        powers[powers.len() - 1]
    );
}
