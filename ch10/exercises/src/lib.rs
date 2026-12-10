//! Chapter 10 exercises, with tests.
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

// Exercise 1: adding up lines with `?`.
pub fn sum_lines(text: &str) -> Result<i64, ParseIntError> {
    let mut total = 0;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += line.parse::<i64>()?;
    }
    Ok(total)
}

// Exercise 2: a custom error with `From`.
#[derive(Debug, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, PartialEq)]
pub enum PointError {
    MissingComma,
    BadNumber(ParseIntError),
}

impl fmt::Display for PointError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PointError::MissingComma => write!(f, "expected two numbers separated by ','"),
            PointError::BadNumber(_) => write!(f, "a coordinate is not a whole number"),
        }
    }
}

impl Error for PointError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            PointError::BadNumber(error) => Some(error),
            PointError::MissingComma => None,
        }
    }
}

impl From<ParseIntError> for PointError {
    fn from(error: ParseIntError) -> Self {
        PointError::BadNumber(error)
    }
}

pub fn parse_point(text: &str) -> Result<Point, PointError> {
    let (x, y) = text.split_once(',').ok_or(PointError::MissingComma)?;
    let x = x.trim().parse()?;
    let y = y.trim().parse()?;
    Ok(Point { x, y })
}

// Exercise 3: from `Option` to `Result`.
pub fn lookup(settings: &HashMap<String, u32>, key: &str) -> Result<u32, String> {
    settings
        .get(key)
        .copied()
        .ok_or_else(|| format!("no setting called {key:?}"))
}

// Exercise 4: arithmetic that can fail.
#[derive(Debug, PartialEq)]
pub enum MathError {
    Empty,
    Overflow,
}

pub fn checked_average(values: &[i32]) -> Result<i32, MathError> {
    if values.is_empty() {
        return Err(MathError::Empty);
    }
    let mut total: i32 = 0;
    for value in values {
        total = total.checked_add(*value).ok_or(MathError::Overflow)?;
    }
    let count = i32::try_from(values.len()).map_err(|_| MathError::Overflow)?;
    Ok(total / count)
}

// Exercise 5: reporting a chain of causes.
pub fn report(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut current = error.source();
    while let Some(cause) = current {
        text.push_str("\n  caused by: ");
        text.push_str(&cause.to_string());
        current = cause.source();
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_1() {
        assert_eq!(sum_lines("1\n2\n\n 3 \n"), Ok(6));
        assert_eq!(sum_lines(""), Ok(0));
        let error = sum_lines("1\ntwo").unwrap_err();
        assert_eq!(error.to_string(), "invalid digit found in string");
    }

    #[test]
    fn exercise_2() {
        assert_eq!(parse_point("3, -4"), Ok(Point { x: 3, y: -4 }));
        assert_eq!(parse_point("3 4"), Err(PointError::MissingComma));
        assert!(matches!(
            parse_point("3,four"),
            Err(PointError::BadNumber(_))
        ));
        assert!(matches!(parse_point(",4"), Err(PointError::BadNumber(_))));
    }

    #[test]
    fn exercise_3() {
        let mut settings = HashMap::new();
        settings.insert(String::from("retries"), 3);
        assert_eq!(lookup(&settings, "retries"), Ok(3));
        assert_eq!(
            lookup(&settings, "timeout"),
            Err(String::from("no setting called \"timeout\""))
        );
    }

    #[test]
    fn exercise_4() {
        assert_eq!(checked_average(&[2, 4, 9]), Ok(5));
        assert_eq!(checked_average(&[]), Err(MathError::Empty));
        assert_eq!(checked_average(&[i32::MAX, 1]), Err(MathError::Overflow));
    }

    #[test]
    fn exercise_5() {
        let error = parse_point("3,four").unwrap_err();
        assert_eq!(
            report(&error),
            "a coordinate is not a whole number\n  caused by: invalid digit found in string"
        );
        assert_eq!(
            report(&PointError::MissingComma),
            "expected two numbers separated by ','"
        );
    }
}
