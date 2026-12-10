//! Chapter 15 exercises: solutions, checked by the tests at the bottom.
use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Mul};
use std::str::FromStr;

// Exercises 1 and 2: a fraction that prints itself and does arithmetic.

/// A fraction, always stored in lowest terms with a positive denominator,
/// so the derived `PartialEq` compares values: 2/4 == 1/2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fraction {
    numerator: i64,
    denominator: i64,
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Fraction {
    /// # Panics
    ///
    /// If `denominator` is zero.
    pub fn new(numerator: i64, denominator: i64) -> Fraction {
        assert!(denominator != 0, "a fraction's denominator can't be zero");
        let sign = if denominator < 0 { -1 } else { 1 };
        let divisor = gcd(numerator, denominator);
        Fraction {
            numerator: sign * numerator / divisor,
            denominator: sign * denominator / divisor,
        }
    }
}

impl fmt::Display for Fraction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.denominator == 1 {
            write!(f, "{}", self.numerator)
        } else {
            write!(f, "{}/{}", self.numerator, self.denominator)
        }
    }
}

impl Add for Fraction {
    type Output = Fraction;

    fn add(self, other: Fraction) -> Fraction {
        Fraction::new(
            self.numerator * other.denominator + other.numerator * self.denominator,
            self.denominator * other.denominator,
        )
    }
}

impl Mul for Fraction {
    type Output = Fraction;

    fn mul(self, other: Fraction) -> Fraction {
        Fraction::new(
            self.numerator * other.numerator,
            self.denominator * other.denominator,
        )
    }
}

/// Fractions have a total order, so they can be sorted. Denominators are
/// positive, so cross-multiplying keeps the direction of the comparison.
impl Ord for Fraction {
    fn cmp(&self, other: &Fraction) -> Ordering {
        (self.numerator * other.denominator).cmp(&(other.numerator * self.denominator))
    }
}

impl PartialOrd for Fraction {
    fn partial_cmp(&self, other: &Fraction) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// Exercise 3: versions that parse and sort.

/// Derived `Ord` compares fields in order: major, then minor, then patch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

fn number(part: &str, text: &str) -> Result<u32, String> {
    match part.parse() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!("{part:?} is not a number in {text:?}")),
    }
}

impl FromStr for Version {
    type Err = String;

    fn from_str(text: &str) -> Result<Version, String> {
        let parts: Vec<&str> = text.split('.').collect();
        let [major, minor, patch] = parts[..] else {
            return Err(format!("expected major.minor.patch, got {text:?}"));
        };
        Ok(Version {
            major: number(major, text)?,
            minor: number(minor, text)?,
            patch: number(patch, text)?,
        })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The newest of the versions that parse; the others are skipped.
/// (`None` < `Some(_)`, so `Option<Version>` can use `max` too.)
pub fn latest(texts: &[&str]) -> Option<Version> {
    let mut best: Option<Version> = None;
    for text in texts {
        if let Ok(version) = text.parse::<Version>() {
            best = best.max(Some(version));
        }
    }
    best
}

// Exercise 4: a colour from "#ff8800".

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ColourError {
    MissingHash,
    WrongLength(usize),
    NotHex(String),
}

impl fmt::Display for ColourError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ColourError::MissingHash => write!(f, "a colour starts with #"),
            ColourError::WrongLength(n) => write!(f, "expected 6 hex digits, found {n}"),
            ColourError::NotHex(pair) => write!(f, "{pair:?} is not hexadecimal"),
        }
    }
}

impl std::error::Error for ColourError {}

fn channel(pair: &str) -> Result<u8, ColourError> {
    // `from_str_radix` would accept "+f", so check the digits first.
    for c in pair.chars() {
        if !c.is_ascii_hexdigit() {
            return Err(ColourError::NotHex(pair.to_string()));
        }
    }
    Ok(u8::from_str_radix(pair, 16).expect("two hex digits always fit in a u8"))
}

impl TryFrom<&str> for Rgb {
    type Error = ColourError;

    fn try_from(text: &str) -> Result<Rgb, ColourError> {
        let Some(digits) = text.strip_prefix('#') else {
            return Err(ColourError::MissingHash);
        };
        // Checking for ASCII first means every byte is one character,
        // so slicing two bytes at a time can't split a character.
        if digits.len() != 6 || !digits.is_ascii() {
            return Err(ColourError::WrongLength(digits.chars().count()));
        }
        Ok(Rgb {
            red: channel(&digits[0..2])?,
            green: channel(&digits[2..4])?,
            blue: channel(&digits[4..6])?,
        })
    }
}

// Exercise 5: a transaction that rolls back unless committed.

/// Changes `balance` as it goes; dropping it without `commit` restores the
/// balance it started from, however the scope is left.
pub struct Transaction<'a> {
    balance: &'a mut i64,
    start: i64,
    committed: bool,
}

impl<'a> Transaction<'a> {
    pub fn begin(balance: &'a mut i64) -> Transaction<'a> {
        let start = *balance;
        Transaction {
            balance,
            start,
            committed: false,
        }
    }

    pub fn apply(&mut self, amount: i64) -> Result<(), String> {
        if *self.balance + amount < 0 {
            return Err(format!("{amount} would overdraw {}", self.balance));
        }
        *self.balance += amount;
        Ok(())
    }

    /// Takes `self` by value: after `commit` the transaction is gone, and its
    /// `drop` sees `committed` set.
    pub fn commit(mut self) {
        self.committed = true;
    }
}

impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        if !self.committed {
            *self.balance = self.start;
        }
    }
}

/// Applies every amount, or none of them.
pub fn transfer_all(balance: &mut i64, amounts: &[i64]) -> Result<(), String> {
    let mut transaction = Transaction::begin(balance);
    for &amount in amounts {
        transaction.apply(amount)?;
    }
    transaction.commit();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractions_reduce_and_print() {
        assert_eq!(Fraction::new(2, 4).to_string(), "1/2");
        assert_eq!(Fraction::new(3, -6).to_string(), "-1/2");
        assert_eq!(Fraction::new(8, 4).to_string(), "2");
        assert_eq!(Fraction::new(0, 5).to_string(), "0");
        assert_eq!(Fraction::new(2, 4), Fraction::new(1, 2));
        assert_eq!(
            format!("{:?}", Fraction::new(2, 4)),
            "Fraction { numerator: 1, denominator: 2 }"
        );
    }

    #[test]
    #[should_panic(expected = "denominator can't be zero")]
    fn zero_denominator_panics() {
        Fraction::new(1, 0);
    }

    #[test]
    fn fractions_add_multiply_and_sort() {
        let half = Fraction::new(1, 2);
        let third = Fraction::new(1, 3);
        assert_eq!((half + third).to_string(), "5/6");
        assert_eq!((half * third).to_string(), "1/6");
        assert_eq!(half + half, Fraction::new(1, 1));
        let mut list = vec![half, Fraction::new(-3, 4), third, Fraction::new(5, 4)];
        list.sort();
        let mut shown = Vec::new();
        for fraction in &list {
            shown.push(fraction.to_string());
        }
        assert_eq!(shown, ["-3/4", "1/3", "1/2", "5/4"]);
    }

    #[test]
    fn versions_parse_and_sort_numerically() {
        let version: Version = "1.10.0".parse().unwrap();
        assert_eq!(version.to_string(), "1.10.0");
        assert!(version > "1.9.7".parse().unwrap());
        assert_eq!(
            "1.2".parse::<Version>(),
            Err(String::from("expected major.minor.patch, got \"1.2\""))
        );
        assert_eq!(
            "1.x.0".parse::<Version>(),
            Err(String::from("\"x\" is not a number in \"1.x.0\""))
        );
        let newest = latest(&["0.9.0", "1.10.0", "banana", "1.9.12"]);
        assert_eq!(newest.unwrap().to_string(), "1.10.0");
        assert_eq!(latest(&["nope"]), None);
    }

    #[test]
    fn colours_parse_from_hex() {
        let orange = Rgb {
            red: 255,
            green: 136,
            blue: 0,
        };
        assert_eq!(Rgb::try_from("#ff8800"), Ok(orange));
        let colour: Rgb = "#0A0b0C".try_into().unwrap();
        assert_eq!(
            colour,
            Rgb {
                red: 10,
                green: 11,
                blue: 12
            }
        );
        assert_eq!(Rgb::try_from("ff8800"), Err(ColourError::MissingHash));
        assert_eq!(Rgb::try_from("#fff"), Err(ColourError::WrongLength(3)));
        assert_eq!(
            Rgb::try_from("#ff88zz"),
            Err(ColourError::NotHex(String::from("zz")))
        );
        assert_eq!(
            Rgb::try_from("#ff88zz").unwrap_err().to_string(),
            "\"zz\" is not hexadecimal"
        );
        assert_eq!(
            Rgb::try_from("#+f8800"),
            Err(ColourError::NotHex(String::from("+f")))
        );
        assert_eq!(
            Rgb::try_from("#ff88é").unwrap_err(),
            ColourError::WrongLength(5)
        );
    }

    #[test]
    fn transactions_commit_or_roll_back() {
        let mut balance = 100;
        assert_eq!(transfer_all(&mut balance, &[50, -30]), Ok(()));
        assert_eq!(balance, 120);
        assert_eq!(
            transfer_all(&mut balance, &[-100, -50]),
            Err(String::from("-50 would overdraw 20"))
        );
        assert_eq!(balance, 120, "the first change was rolled back");

        {
            let mut transaction = Transaction::begin(&mut balance);
            transaction.apply(5).unwrap();
            // Dropped here without commit.
        }
        assert_eq!(balance, 120);
    }
}
