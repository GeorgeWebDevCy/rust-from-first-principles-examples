//! Chapter 28 exercises: worked answers, checked by the tests at the bottom. The
//! tests count allocations with the allocator in `counting.rs`.

use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{self, BufRead};

#[cfg(test)]
mod counting;

/// Exercise 1 (★): joins words with a separator, allocating exactly once.
pub fn join_with_capacity(words: &[&str], separator: &str) -> String {
    let length = words.iter().map(|word| word.len()).sum::<usize>()
        + separator.len() * words.len().saturating_sub(1);
    let mut joined = String::with_capacity(length);
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            joined.push_str(separator);
        }
        joined.push_str(word);
    }
    joined
}

/// Exercise 2 (★): C's layout, fields in the order written. 24 bytes.
#[repr(C)]
pub struct Loose {
    pub flag: u8,
    pub total: u64,
    pub level: u8,
    pub count: u32,
}

/// The same fields, largest first: 16 bytes.
#[repr(C)]
pub struct Tight {
    pub total: u64,
    pub count: u32,
    pub flag: u8,
    pub level: u8,
}

/// Exercise 3 (★★): the word with a capital first letter, allocating only if it
/// needs changing.
pub fn capitalise(word: &str) -> Cow<'_, str> {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) if first.is_lowercase() => {
            let mut capitalised = String::with_capacity(word.len());
            capitalised.extend(first.to_uppercase());
            capitalised.push_str(chars.as_str());
            Cow::Owned(capitalised)
        }
        _ => Cow::Borrowed(word),
    }
}

/// Exercise 4 (★★): counts the words of `text` into `counts`, allocating a `String`
/// only for words not counted before.
pub fn count_words(text: &str, counts: &mut HashMap<String, usize>) {
    for word in text.split_whitespace() {
        // `get_mut` takes a `&str`, so looking up a known word allocates nothing.
        if let Some(count) = counts.get_mut(word) {
            *count += 1;
        } else {
            counts.insert(word.to_string(), 1);
        }
    }
}

/// Exercise 5 (★★): one particle, as a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

/// Moves every particle on by `dt` seconds.
pub fn step_structs(particles: &mut [Particle], dt: f32) {
    for particle in particles {
        particle.x += particle.vx * dt;
        particle.y += particle.vy * dt;
    }
}

/// The same particles, one field at a time.
#[derive(Debug, Default, PartialEq)]
pub struct Particles {
    pub xs: Vec<f32>,
    pub ys: Vec<f32>,
    pub vxs: Vec<f32>,
    pub vys: Vec<f32>,
}

impl Particles {
    pub fn from_structs(particles: &[Particle]) -> Particles {
        Particles {
            xs: particles.iter().map(|p| p.x).collect(),
            ys: particles.iter().map(|p| p.y).collect(),
            vxs: particles.iter().map(|p| p.vx).collect(),
            vys: particles.iter().map(|p| p.vy).collect(),
        }
    }

    /// Moves every particle on by `dt` seconds: two simple loops over arrays.
    pub fn step(&mut self, dt: f32) {
        for (x, vx) in self.xs.iter_mut().zip(&self.vxs) {
            *x += vx * dt;
        }
        for (y, vy) in self.ys.iter_mut().zip(&self.vys) {
            *y += vy * dt;
        }
    }
}

/// Exercise 6 (★★★): the longest line, reading into one reused buffer and keeping
/// the best line in another, so allocations don't grow with the number of lines.
pub fn longest_line(mut reader: impl BufRead) -> io::Result<Option<String>> {
    let mut line = String::new();
    let mut longest: Option<String> = None;
    while reader.read_line(&mut line)? > 0 {
        let text = line.trim_end_matches(['\n', '\r']);
        match &mut longest {
            Some(best) if text.len() <= best.len() => {}
            Some(best) => {
                best.clear();
                best.push_str(text);
            }
            None => longest = Some(text.to_string()),
        }
        line.clear();
    }
    Ok(longest)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::counting::allocations;
    use super::*;

    #[test]
    fn exercise_1_allocates_once() {
        let words = ["fog", "over", "the", "harbour"];
        let (joined, count) = allocations(|| join_with_capacity(&words, ", "));
        assert_eq!(joined, "fog, over, the, harbour");
        assert_eq!(joined.capacity(), joined.len());
        assert_eq!(count, 1);
        assert_eq!(allocations(|| join_with_capacity(&[], "-")).1, 0);
    }

    #[test]
    fn exercise_2_tight_is_smaller() {
        assert_eq!(size_of::<Loose>(), 24);
        assert_eq!(size_of::<Tight>(), 16);
    }

    #[test]
    fn exercise_3_borrows_when_it_can() {
        let (word, count) = allocations(|| capitalise("Harbour"));
        assert!(matches!(word, Cow::Borrowed("Harbour")));
        assert_eq!(count, 0);
        let (word, count) = allocations(|| capitalise("éclair"));
        assert_eq!(word, "Éclair");
        assert_eq!(count, 1);
        assert_eq!(capitalise(""), "");
        assert_eq!(capitalise("42"), "42");
    }

    #[test]
    fn exercise_4_allocates_for_new_words_only() {
        let mut counts = HashMap::with_capacity(16);
        let (_, count) = allocations(|| count_words("fog fog harbour fog gulls", &mut counts));
        assert_eq!(count, 3);
        let (_, count) = allocations(|| count_words("gulls fog harbour", &mut counts));
        assert_eq!(count, 0);
        assert_eq!(counts["fog"], 4);
        assert_eq!(counts["gulls"], 2);
    }

    #[test]
    fn exercise_5_both_layouts_agree() {
        let mut structs: Vec<Particle> = (0..10)
            .map(|i| Particle {
                x: i as f32,
                y: 0.0,
                vx: 1.0,
                vy: i as f32 / 2.0,
            })
            .collect();
        let mut arrays = Particles::from_structs(&structs);
        for _ in 0..3 {
            step_structs(&mut structs, 0.5);
            arrays.step(0.5);
        }
        assert_eq!(arrays, Particles::from_structs(&structs));
        assert_eq!(structs[4].x, 5.5);
    }

    #[test]
    fn exercise_6_allocations_stay_few() {
        let text: String = (0..1000)
            .map(|i| format!("{}\n", "~".repeat(i * 7 % 101)))
            .collect();
        let (longest, count) = allocations(|| longest_line(Cursor::new(text.as_bytes())));
        assert_eq!(longest.unwrap().map(|line| line.len()), Some(100));
        assert!(count < 20, "{count} allocations");
        assert_eq!(longest_line(Cursor::new("")).unwrap(), None);
        assert_eq!(
            longest_line(Cursor::new("a\r\nbbb\r\ncc"))
                .unwrap()
                .as_deref(),
            Some("bbb")
        );
    }
}
