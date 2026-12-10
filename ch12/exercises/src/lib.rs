//! Chapter 12 exercises: code to test, with the tests as solutions.

// Exercise 1: leap years.
pub fn is_leap_year(year: u32) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

// Exercise 2: a grid that refuses to be empty.
#[derive(Debug)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<u8>,
}

impl Grid {
    /// # Panics
    ///
    /// Panics if either dimension is zero.
    pub fn new(width: usize, height: usize) -> Grid {
        assert!(width > 0 && height > 0, "a grid needs at least one cell");
        Grid {
            width,
            height,
            cells: vec![0; width * height],
        }
    }

    pub fn set(&mut self, x: usize, y: usize, value: u8) {
        assert!(
            x < self.width && y < self.height,
            "({x}, {y}) is outside the grid"
        );
        self.cells[y * self.width + x] = value;
    }

    pub fn get(&self, x: usize, y: usize) -> Option<u8> {
        if x < self.width && y < self.height {
            Some(self.cells[y * self.width + x])
        } else {
            None
        }
    }
}

// Exercise 3: a stack, tested from `tests/stack.rs`.
#[derive(Debug, Default)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { items: Vec::new() }
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

// Exercises 4 and 5: a Caesar cipher.

/// Shifts each ASCII letter `shift` places along the alphabet, wrapping around and
/// keeping its case. Other characters are unchanged.
///
/// ```
/// use ch12_exercises::caesar;
///
/// assert_eq!(caesar("Hello, Zed!", 3), "Khoor, Chg!");
/// assert_eq!(caesar(&caesar("Lumen", 7), 26 - 7), "Lumen");
/// ```
pub fn caesar(text: &str, shift: u8) -> String {
    let shift = shift % 26;
    text.chars()
        .map(|c| {
            let base = if c.is_ascii_lowercase() {
                b'a'
            } else if c.is_ascii_uppercase() {
                b'A'
            } else {
                return c;
            };
            ((c as u8 - base + shift) % 26 + base) as char
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn exercise_1_leap_years() {
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2026));
        assert!(!is_leap_year(1900), "divisible by 100 but not by 400");
        assert!(is_leap_year(2000), "divisible by 400");
    }

    #[test]
    #[should_panic(expected = "at least one cell")]
    fn exercise_2_empty_grid_panics() {
        Grid::new(0, 3);
    }

    #[test]
    #[should_panic(expected = "(5, 0) is outside the grid")]
    fn exercise_2_setting_outside_panics() {
        Grid::new(2, 2).set(5, 0, 1);
    }

    #[test]
    fn exercise_2_get_outside_is_none() {
        let mut grid = Grid::new(2, 2);
        grid.set(1, 1, 9);
        assert_eq!(grid.get(1, 1), Some(9));
        assert_eq!(grid.get(2, 0), None);
    }

    proptest! {
        #[test]
        fn exercise_4_shifting_back_restores_the_text(text in "\\PC{0,30}", shift in 0u8..26) {
            prop_assert_eq!(caesar(&caesar(&text, shift), 26 - shift), text);
        }

        #[test]
        fn exercise_4_length_in_characters_is_unchanged(text in "\\PC{0,30}", shift in any::<u8>()) {
            prop_assert_eq!(caesar(&text, shift).chars().count(), text.chars().count());
        }
    }
}
