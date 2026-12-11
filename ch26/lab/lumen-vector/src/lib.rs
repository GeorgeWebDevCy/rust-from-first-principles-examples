//! Dense vectors of `f32`: the numbers a search engine compares documents
//! with, and later the embeddings an AI model produces.
//!
//! ```
//! use lumen_vector::Vector;
//!
//! let a = Vector::from([1.0, 2.0, 0.0]);
//! let b: Vector = "[2, 4, 0]".parse()?;
//! assert_eq!(&a * 2.0, b);
//! assert_eq!(a.cosine_similarity(&b), Some(1.0));
//! println!("{:.2}", &a + &b); // [3.00, 6.00, 0.00]
//! # Ok::<(), lumen_vector::ParseVectorError>(())
//! ```
use std::fmt;
use std::ops::{Add, AddAssign, Index, IndexMut, Mul, Neg, Sub};
use std::str::FromStr;

/// A list of `f32` values with vector arithmetic.
///
/// It derives `PartialEq` but not `Eq` or `Hash`: `f32` has neither, because
/// NaN is not equal to itself. `Default` is the empty vector.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Vector(Vec<f32>);

impl Vector {
    /// A vector of `len` zeros.
    pub fn zeros(len: usize) -> Vector {
        Vector(vec![0.0; len])
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, f32> {
        self.0.iter()
    }

    /// The sum of the products of matching values.
    ///
    /// # Panics
    ///
    /// If the vectors have different lengths.
    pub fn dot(&self, other: &Vector) -> f32 {
        same_length(self, other, "take the dot product of");
        self.iter().zip(other).map(|(a, b)| a * b).sum()
    }

    /// The vector's length in space (its Euclidean norm).
    pub fn norm(&self) -> f32 {
        self.dot(self).sqrt()
    }

    /// The vector scaled to norm 1, or `None` for a zero vector, which has no
    /// direction.
    pub fn normalised(&self) -> Option<Vector> {
        let norm = self.norm();
        if norm == 0.0 {
            None
        } else {
            Some(self * (1.0 / norm))
        }
    }

    /// The cosine of the angle between the vectors: 1 for the same direction,
    /// 0 for unrelated (at right angles), -1 for opposite. `None` if either is
    /// a zero vector.
    ///
    /// # Panics
    ///
    /// If the vectors have different lengths.
    pub fn cosine_similarity(&self, other: &Vector) -> Option<f32> {
        let norms = self.norm() * other.norm();
        if norms == 0.0 {
            return None;
        }
        // Rounding can push the result a hair outside [-1, 1].
        Some((self.dot(other) / norms).clamp(-1.0, 1.0))
    }
}

fn same_length(a: &Vector, b: &Vector, operation: &str) {
    assert!(
        a.len() == b.len(),
        "can't {operation} vectors of lengths {} and {}",
        a.len(),
        b.len()
    );
}

/// `[1, 2.5, 3]`; a precision applies to every value: `{:.2}` gives
/// `[1.00, 2.50, 3.00]`.
impl fmt::Display for Vector {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[")?;
        for (i, value) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            match f.precision() {
                Some(places) => write!(f, "{value:.places$}")?,
                None => write!(f, "{value}")?,
            }
        }
        write!(f, "]")
    }
}

/// Why a string isn't a vector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseVectorError {
    /// The text doesn't start with `[` and end with `]`.
    MissingBrackets,
    /// The value at `position` (counting from 1) isn't a finite number.
    BadNumber { position: usize, text: String },
}

impl fmt::Display for ParseVectorError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseVectorError::MissingBrackets => write!(f, "a vector is written [a, b, ...]"),
            ParseVectorError::BadNumber { position, text } => {
                write!(f, "value {position} ({text:?}) is not a finite number")
            }
        }
    }
}

impl std::error::Error for ParseVectorError {}

/// Parses the form `Display` writes, so `text.parse::<Vector>()` works.
impl FromStr for Vector {
    type Err = ParseVectorError;

    fn from_str(text: &str) -> Result<Vector, ParseVectorError> {
        let Some(inside) = text.trim().strip_prefix('[') else {
            return Err(ParseVectorError::MissingBrackets);
        };
        let Some(inside) = inside.strip_suffix(']') else {
            return Err(ParseVectorError::MissingBrackets);
        };
        let mut values = Vec::new();
        if inside.trim().is_empty() {
            return Ok(Vector(values));
        }
        for (i, part) in inside.split(',').enumerate() {
            let part = part.trim();
            match part.parse::<f32>() {
                Ok(value) if value.is_finite() => values.push(value),
                _ => {
                    return Err(ParseVectorError::BadNumber {
                        position: i + 1,
                        text: part.to_string(),
                    });
                }
            }
        }
        Ok(Vector(values))
    }
}

impl From<Vec<f32>> for Vector {
    fn from(values: Vec<f32>) -> Vector {
        Vector(values)
    }
}

/// From an array of any length: `Vector::from([1.0, 2.0])`.
impl<const N: usize> From<[f32; N]> for Vector {
    fn from(values: [f32; N]) -> Vector {
        Vector(values.to_vec())
    }
}

/// Back to a plain `Vec<f32>`, without copying.
impl From<Vector> for Vec<f32> {
    fn from(vector: Vector) -> Vec<f32> {
        vector.0
    }
}

/// `collect()` into a `Vector`.
impl FromIterator<f32> for Vector {
    fn from_iter<I: IntoIterator<Item = f32>>(values: I) -> Vector {
        Vector(values.into_iter().collect())
    }
}

/// `for value in &vector`, and `zip(&vector)`.
impl<'a> IntoIterator for &'a Vector {
    type Item = &'a f32;
    type IntoIter = std::slice::Iter<'a, f32>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl AsRef<[f32]> for Vector {
    fn as_ref(&self) -> &[f32] {
        &self.0
    }
}

impl Index<usize> for Vector {
    type Output = f32;

    fn index(&self, i: usize) -> &f32 {
        &self.0[i]
    }
}

impl IndexMut<usize> for Vector {
    fn index_mut(&mut self, i: usize) -> &mut f32 {
        &mut self.0[i]
    }
}

/// `a += &b` adds in place, with no new allocation.
///
/// # Panics
///
/// If the vectors have different lengths.
impl AddAssign<&Vector> for Vector {
    fn add_assign(&mut self, other: &Vector) {
        same_length(self, other, "add");
        for (a, b) in self.0.iter_mut().zip(&other.0) {
            *a += b;
        }
    }
}

/// `&a + &b` borrows both and returns a new vector.
impl Add for &Vector {
    type Output = Vector;

    fn add(self, other: &Vector) -> Vector {
        let mut sum = self.clone();
        sum += other;
        sum
    }
}

/// `&a - &b`.
impl Sub for &Vector {
    type Output = Vector;

    fn sub(self, other: &Vector) -> Vector {
        same_length(self, other, "subtract");
        self.iter().zip(other).map(|(a, b)| a - b).collect()
    }
}

/// `v * 2.0` reuses `v`'s storage: it takes `v` by value.
impl Mul<f32> for Vector {
    type Output = Vector;

    fn mul(mut self, factor: f32) -> Vector {
        for value in &mut self.0 {
            *value *= factor;
        }
        self
    }
}

/// `&v * 2.0` leaves `v` alone and returns a new vector.
impl Mul<f32> for &Vector {
    type Output = Vector;

    fn mul(self, factor: f32) -> Vector {
        self.clone() * factor
    }
}

/// `2.0 * v`: the implementation belongs to `f32`, with `Vector` on the right.
impl Mul<Vector> for f32 {
    type Output = Vector;

    fn mul(self, vector: Vector) -> Vector {
        vector * self
    }
}

impl Neg for Vector {
    type Output = Vector;

    fn neg(self) -> Vector {
        self * -1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_with_and_without_precision() {
        let v = Vector::from([1.0, 2.5, -3.0]);
        assert_eq!(v.to_string(), "[1, 2.5, -3]");
        assert_eq!(format!("{v:.2}"), "[1.00, 2.50, -3.00]");
        assert_eq!(Vector::default().to_string(), "[]");
    }

    #[test]
    fn parses_what_it_displays() {
        let v = Vector::from([0.5, -2.0, 10.0]);
        assert_eq!(v.to_string().parse::<Vector>(), Ok(v));
        assert_eq!(" [ 1 ,2 ] ".parse(), Ok(Vector::from([1.0, 2.0])));
        assert_eq!("[]".parse(), Ok(Vector::default()));
        assert_eq!(
            "1, 2".parse::<Vector>(),
            Err(ParseVectorError::MissingBrackets)
        );
        let error = "[1, two]".parse::<Vector>().unwrap_err();
        assert_eq!(
            error.to_string(),
            "value 2 (\"two\") is not a finite number"
        );
        assert!("[1, NaN]".parse::<Vector>().is_err());
        assert!("[1,]".parse::<Vector>().is_err());
    }

    #[test]
    fn arithmetic() {
        let a = Vector::from([1.0, 2.0]);
        let b = Vector::from([3.0, -1.0]);
        assert_eq!(&a + &b, Vector::from([4.0, 1.0]));
        assert_eq!(&a - &b, Vector::from([-2.0, 3.0]));
        assert_eq!(&a * 3.0, Vector::from([3.0, 6.0]));
        assert_eq!(3.0 * a.clone(), Vector::from([3.0, 6.0]));
        assert_eq!(-b.clone(), Vector::from([-3.0, 1.0]));
        let mut c = a.clone();
        c += &b;
        c[0] = 10.0;
        assert_eq!((c[0], c[1]), (10.0, 1.0));
        assert_eq!(a.dot(&b), 1.0);
        assert_eq!(Vector::from([3.0, 4.0]).norm(), 5.0);
    }

    #[test]
    #[should_panic(expected = "can't add vectors of lengths 2 and 3")]
    fn adding_different_lengths_panics() {
        let _ = &Vector::zeros(2) + &Vector::zeros(3);
    }

    #[test]
    fn cosine_similarity() {
        let a = Vector::from([1.0, 0.0]);
        assert_eq!(a.cosine_similarity(&Vector::from([5.0, 0.0])), Some(1.0));
        assert_eq!(a.cosine_similarity(&Vector::from([0.0, 2.0])), Some(0.0));
        assert_eq!(a.cosine_similarity(&Vector::from([-1.0, 0.0])), Some(-1.0));
        assert_eq!(a.cosine_similarity(&Vector::zeros(2)), None);
        assert_eq!(Vector::zeros(2).normalised(), None);
        assert_eq!(
            Vector::from([3.0, 4.0]).normalised(),
            Some(Vector::from([0.6, 0.8]))
        );
    }

    #[test]
    fn converts_to_and_from_vec() {
        let v = Vector::from(vec![1.0, 2.0]);
        assert_eq!(v.as_ref(), &[1.0, 2.0]);
        let back: Vec<f32> = v.into();
        assert_eq!(back, [1.0, 2.0]);
    }
}
