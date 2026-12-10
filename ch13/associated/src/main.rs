//! Associated constants and associated types.
use std::marker::PhantomData;

/// A unit of length. Each unit is a type, and its facts are constants.
trait Unit {
    const SYMBOL: &'static str;
    const METRES: f64;
}

struct Metres;
struct Feet;
struct Miles;

impl Unit for Metres {
    const SYMBOL: &'static str = "m";
    const METRES: f64 = 1.0;
}

impl Unit for Feet {
    const SYMBOL: &'static str = "ft";
    const METRES: f64 = 0.3048;
}

impl Unit for Miles {
    const SYMBOL: &'static str = "mi";
    const METRES: f64 = 1609.344;
}

/// Converts between two units, chosen by type.
fn convert<From: Unit, To: Unit>(value: f64) -> f64 {
    value * From::METRES / To::METRES
}

/// A length that carries its unit in its type.
struct Length<U: Unit> {
    value: f64,
    unit: PhantomData<U>,
}

// `#[derive(Clone, Copy)]` would require `U: Copy`, which the unit types aren't,
// so the two traits are implemented by hand, with no bound on `U`.
impl<U: Unit> Clone for Length<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U: Unit> Copy for Length<U> {}

impl<U: Unit> Length<U> {
    fn new(value: f64) -> Self {
        Length {
            value,
            unit: PhantomData,
        }
    }

    fn to<V: Unit>(self) -> Length<V> {
        Length::new(convert::<U, V>(self.value))
    }

    /// Only lengths in the same unit can be added.
    fn plus(self, other: Length<U>) -> Length<U> {
        Length::new(self.value + other.value)
    }

    fn show(&self) -> String {
        format!("{:.2} {}", self.value, U::SYMBOL)
    }
}

/// Counts down to 1. `Iterator`'s associated type `Item` says what it produces.
struct Countdown {
    next: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next == 0 {
            return None;
        }
        self.next -= 1;
        Some(self.next + 1)
    }
}

/// A generic trait: a type may implement `From<T>` for many different `T`s.
struct Celsius(f64);

impl From<f64> for Celsius {
    fn from(degrees: f64) -> Self {
        Celsius(degrees)
    }
}

impl From<i32> for Celsius {
    fn from(degrees: i32) -> Self {
        Celsius(f64::from(degrees))
    }
}

fn main() {
    println!(
        "{} {} = {:.2} {}",
        10,
        Feet::SYMBOL,
        convert::<Feet, Metres>(10.0),
        Metres::SYMBOL
    );
    println!("a marathon is {:.2} mi", convert::<Metres, Miles>(42_195.0));

    let run = Length::<Miles>::new(3.0);
    let walk = Length::<Miles>::new(1.5);
    println!("{}", run.plus(walk).show());
    println!("{}", run.to::<Feet>().show());

    for n in (Countdown { next: 3 }) {
        print!("{n}... ");
    }
    println!("lift-off");

    let warm = Celsius::from(21.5);
    let cold: Celsius = (-4).into();
    println!("{:.1} °C and {:.1} °C", warm.0, cold.0);
}
