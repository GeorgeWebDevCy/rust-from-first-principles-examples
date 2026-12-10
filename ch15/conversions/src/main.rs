//! Conversions (`From`, `Into`, `TryFrom`), `Default`, and borrowing traits (`AsRef`, `Borrow`).
use std::collections::HashMap;
use std::fmt;
use std::path::Path;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Rgb {
    red: u8,
    green: u8,
    blue: u8,
}

/// Infallible: every `(u8, u8, u8)` is a colour.
impl From<(u8, u8, u8)> for Rgb {
    fn from((red, green, blue): (u8, u8, u8)) -> Rgb {
        Rgb { red, green, blue }
    }
}

/// Infallible too: the low 24 bits of a number such as `0xff8800`.
impl From<u32> for Rgb {
    fn from(value: u32) -> Rgb {
        let [_, red, green, blue] = value.to_be_bytes();
        Rgb { red, green, blue }
    }
}

/// A percentage, 0 to 100. Not every `i32` is one, so the conversion can fail.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Percent(u8);

#[derive(Debug, PartialEq)]
struct OutOfRange(i32);

impl fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} is not between 0 and 100", self.0)
    }
}

impl TryFrom<i32> for Percent {
    type Error = OutOfRange;

    fn try_from(value: i32) -> Result<Percent, OutOfRange> {
        if (0..=100).contains(&value) {
            Ok(Percent(value as u8))
        } else {
            Err(OutOfRange(value))
        }
    }
}

/// `FromStr` is what `str::parse` calls: "42%" becomes `Percent(42)`.
impl FromStr for Percent {
    type Err = String;

    fn from_str(text: &str) -> Result<Percent, String> {
        let digits = text.strip_suffix('%').unwrap_or(text);
        let Ok(value) = digits.trim().parse::<i32>() else {
            return Err(format!("not a number: {text:?}"));
        };
        match Percent::try_from(value) {
            Ok(percent) => Ok(percent),
            Err(error) => Err(error.to_string()),
        }
    }
}

/// `Default`, derived: each field's own default.
#[allow(dead_code)] // the fields are only read by the derived `Debug`
#[derive(Debug, Default)]
struct Settings {
    verbose: bool,
    retries: u32,
    name: String,
    format: Format,
}

/// For an enum, `#[default]` marks the default variant.
#[derive(Debug, Default)]
enum Format {
    #[default]
    Text,
    Json,
}

/// Accepts anything that can be viewed as a `str`: `&str`, `String`, `&String`, ...
fn word_count<S: AsRef<str>>(text: S) -> usize {
    text.as_ref().split_whitespace().count()
}

/// The standard library's file functions take `AsRef<Path>` in the same way.
fn extension<P: AsRef<Path>>(path: P) -> Option<String> {
    let extension = path.as_ref().extension()?;
    Some(extension.to_string_lossy().into_owned())
}

fn main() {
    let orange = Rgb::from((255, 136, 0));
    let same: Rgb = 0xff8800.into();
    println!("{orange:?} == {same:?}? {}", orange == same);

    for value in [42, 100, 101, -5] {
        match Percent::try_from(value) {
            Ok(percent) => println!("{value} -> {percent:?}"),
            Err(error) => println!("{value} -> error: {error}"),
        }
    }
    let half: Result<Percent, _> = 50.try_into();
    println!("50.try_into() -> {half:?}");
    for text in ["75%", "250%", "lots"] {
        let parsed: Result<Percent, _> = text.parse();
        println!("{text:?}.parse() -> {parsed:?}");
    }

    let settings = Settings {
        retries: 3,
        ..Settings::default()
    };
    println!("{settings:?}");
    println!("{:?}", Format::Json);

    let owned = String::from("fog over the harbour");
    println!(
        "{} {} {}",
        word_count("ships"),
        word_count(&owned),
        word_count(owned.clone())
    );
    println!(
        "{:?} {:?}",
        extension("notes/plan.md"),
        extension(Path::new("README"))
    );

    // `Borrow`: a map with `String` keys can be searched with a `&str`.
    let mut stock: HashMap<String, u32> = HashMap::new();
    stock.insert(String::from("rope"), 12);
    println!(
        "rope: {:?}, nets: {:?}",
        stock.get("rope"),
        stock.get("nets")
    );
}
