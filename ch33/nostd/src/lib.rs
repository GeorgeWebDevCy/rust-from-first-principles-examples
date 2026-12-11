//! Code for machines without an operating system. `no_std` leaves out the
//! standard library, which needs one for files, threads and the heap, and
//! keeps `core`: types, traits, iterators, `Option`, `Result`, slices and
//! formatting. Tests run on the host, where `std` is available, so the
//! attribute applies only outside tests.
#![cfg_attr(not(test), no_std)]

/// The FNV-1a hash of `bytes`: a few lines, no tables, no heap. Lumen's
/// hashing embedder uses the same function.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// The last `N` readings from a sensor, in a fixed-size array: no heap, and
/// the size is known when the program is compiled.
pub struct Recent<const N: usize> {
    readings: [i32; N],
    next: usize,
    len: usize,
}

impl<const N: usize> Recent<N> {
    pub const fn new() -> Recent<N> {
        Recent {
            readings: [0; N],
            next: 0,
            len: 0,
        }
    }

    /// Records a reading, replacing the oldest once the array is full.
    pub fn push(&mut self, reading: i32) {
        if N == 0 {
            return;
        }
        self.readings[self.next] = reading;
        self.next = (self.next + 1) % N;
        self.len = (self.len + 1).min(N);
    }

    /// The mean of the readings held, or `None` before the first.
    pub fn mean(&self) -> Option<i32> {
        if self.len == 0 {
            return None;
        }
        let total: i64 = self.readings[..self.len]
            .iter()
            .map(|&r| i64::from(r))
            .sum();
        // The mean of `i32`s always fits in an `i32`.
        Some((total / self.len as i64) as i32)
    }
}

impl<const N: usize> Default for Recent<N> {
    fn default() -> Self {
        Recent::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_matches_the_published_values() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    }

    #[test]
    fn only_the_last_readings_count() {
        let mut recent = Recent::<3>::new();
        assert_eq!(recent.mean(), None);
        for reading in [10, 20, 30, 1000] {
            recent.push(reading);
        }
        // 1000 replaced 10.
        assert_eq!(recent.mean(), Some(350));
        let mut extremes = Recent::<2>::new();
        extremes.push(i32::MAX);
        extremes.push(i32::MAX);
        assert_eq!(extremes.mean(), Some(i32::MAX));
    }
}
