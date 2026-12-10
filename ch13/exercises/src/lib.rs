//! Chapter 13 exercises: solutions, checked by the tests at the bottom.
use std::fmt;

// Exercise 1: a trait with a default method.

pub trait Priced {
    fn cents(&self) -> u32;

    fn label(&self) -> String {
        format!("€{}.{:02}", self.cents() / 100, self.cents() % 100)
    }
}

pub struct Book {
    pub title: String,
    pub cents: u32,
}

pub enum Coffee {
    Small,
    Large,
}

impl Priced for Book {
    fn cents(&self) -> u32 {
        self.cents
    }

    fn label(&self) -> String {
        format!(
            "{} at €{}.{:02}",
            self.title,
            self.cents / 100,
            self.cents % 100
        )
    }
}

impl Priced for Coffee {
    fn cents(&self) -> u32 {
        match self {
            Coffee::Small => 250,
            Coffee::Large => 320,
        }
    }
}

pub fn total<T: Priced>(items: &[T]) -> u32 {
    let mut sum = 0;
    for item in items {
        sum += item.cents();
    }
    sum
}

// Exercise 2: a generic function.

pub fn min_max<T: PartialOrd + Copy>(items: &[T]) -> Option<(T, T)> {
    let first = *items.first()?;
    let (mut low, mut high) = (first, first);
    for &item in items {
        if item < low {
            low = item;
        }
        if item > high {
            high = item;
        }
    }
    Some((low, high))
}

// Exercise 3: a generic struct with conditional methods.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval<T> {
    start: T,
    end: T,
}

impl<T: PartialOrd> Interval<T> {
    /// `None` if `start` comes after `end`.
    pub fn new(start: T, end: T) -> Option<Self> {
        if start <= end {
            Some(Interval { start, end })
        } else {
            None
        }
    }

    pub fn contains(&self, value: &T) -> bool {
        self.start <= *value && *value <= self.end
    }

    pub fn overlaps(&self, other: &Interval<T>) -> bool {
        self.start <= other.end && other.start <= self.end
    }
}

impl Interval<f64> {
    pub fn width(&self) -> f64 {
        self.end - self.start
    }
}

// Exercise 4: an iterator, with an associated type.

pub struct Fibonacci {
    current: Option<u64>,
    next: Option<u64>,
}

pub fn fibonacci() -> Fibonacci {
    Fibonacci {
        current: Some(0),
        next: Some(1),
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let value = self.current?;
        self.current = self.next;
        self.next = match self.next {
            Some(next) => value.checked_add(next),
            None => None,
        };
        Some(value)
    }
}

// Exercise 5: a newtype around a foreign type.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct Path(pub Vec<Point>);

impl Path {
    /// The total length of the straight segments between the points.
    pub fn length(&self) -> f64 {
        let mut total = 0.0;
        for pair in self.0.windows(2) {
            let dx = f64::from(pair[1].x - pair[0].x);
            let dy = f64::from(pair[1].y - pair[0].y);
            total += (dx * dx + dy * dy).sqrt();
        }
        total
    }
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, point) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, " -> ")?;
            }
            write!(f, "({}, {})", point.x, point.y)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_1_prices() {
        let book = Book {
            title: String::from("Lumen"),
            cents: 1999,
        };
        assert_eq!(book.label(), "Lumen at €19.99");
        assert_eq!(Coffee::Small.label(), "€2.50");
        assert_eq!(total(&[Coffee::Small, Coffee::Large, Coffee::Large]), 890);
    }

    #[test]
    fn exercise_2_min_max() {
        assert_eq!(min_max(&[4, -2, 9, 0]), Some((-2, 9)));
        assert_eq!(min_max(&['q', 'a', 'z']), Some(('a', 'z')));
        assert_eq!(min_max::<f64>(&[]), None);
    }

    #[test]
    fn exercise_3_intervals() {
        let morning = Interval::new(9, 12).unwrap();
        let lunch = Interval::new(12, 13).unwrap();
        assert!(morning.contains(&10));
        assert!(!morning.contains(&13));
        assert!(morning.overlaps(&lunch));
        assert!(!morning.overlaps(&Interval::new(14, 17).unwrap()));
        assert_eq!(Interval::new(5, 1), None);
        assert_eq!(Interval::new(0.5, 2.0).unwrap().width(), 1.5);
        assert!(Interval::new("fog", "ships").unwrap().contains(&"harbour"));
    }

    #[test]
    fn exercise_4_fibonacci() {
        let first: Vec<u64> = fibonacci().take(8).collect();
        assert_eq!(first, [0, 1, 1, 2, 3, 5, 8, 13]);
        assert_eq!(fibonacci().count(), 94);
        assert_eq!(fibonacci().last(), Some(12_200_160_415_121_876_738));
    }

    #[test]
    fn exercise_5_paths() {
        let path = Path(vec![
            Point { x: 0, y: 0 },
            Point { x: 3, y: 4 },
            Point { x: 3, y: 10 },
        ]);
        assert_eq!(path.to_string(), "(0, 0) -> (3, 4) -> (3, 10)");
        assert_eq!(path.length(), 11.0);
        assert_eq!(Path(Vec::new()).to_string(), "");
    }
}
