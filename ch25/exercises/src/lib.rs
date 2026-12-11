//! Chapter 25 exercises: solutions, checked by the tests at the bottom.

// Exercise 1: the smallest of several values.

/// `smallest!(a, b, ...)` is the smallest of one or more values.
#[macro_export]
macro_rules! smallest {
    ($x:expr $(,)?) => { $x };
    ($x:expr, $($rest:expr),+ $(,)?) => {{
        let first = $x;
        let rest = $crate::smallest!($($rest),+);
        if first < rest { first } else { rest }
    }};
}

// Exercise 2: a vector of strings.

/// `strings!["a", "b"]` is `vec![String::from("a"), String::from("b")]`.
#[macro_export]
macro_rules! strings {
    ($($s:expr),* $(,)?) => {
        vec![$(::std::string::String::from($s)),*]
    };
}

// Exercise 3: a set literal.

/// `set!{1, 2, 3}` is a `HashSet` holding the values.
#[macro_export]
macro_rules! set {
    // With no values there's nothing to insert, and a `mut` set would be warned about.
    () => {
        ::std::collections::HashSet::new()
    };
    ($($value:expr),+ $(,)?) => {{
        let mut set = ::std::collections::HashSet::new();
        $( set.insert($value); )*
        set
    }};
}

// Exercise 4: counting at compile time.

/// `count!(a b c)` is `3`: the number of token trees given, as a constant expression.
#[macro_export]
macro_rules! count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + $crate::count!($($tail)*) };
}

// Exercise 5: implementing a trait for many types.

/// A unit of measure that can say what it's called.
pub trait Unit {
    const SYMBOL: &'static str;
    fn value(&self) -> f64;
    fn show(&self) -> String {
        format!("{} {}", self.value(), Self::SYMBOL)
    }
}

/// `units! { Metres => "m", Seconds => "s" }` declares a newtype over `f64` for each
/// name, implementing `Unit` with that symbol, and `Add` for adding two of them.
#[macro_export]
macro_rules! units {
    ($($name:ident => $symbol:literal),+ $(,)?) => {
        $(
            #[derive(Debug, Clone, Copy, PartialEq)]
            pub struct $name(pub f64);

            impl $crate::Unit for $name {
                const SYMBOL: &'static str = $symbol;
                fn value(&self) -> f64 {
                    self.0
                }
            }

            impl ::std::ops::Add for $name {
                type Output = $name;
                fn add(self, other: $name) -> $name {
                    $name(self.0 + other.0)
                }
            }
        )+
    };
}

units! {
    Metres => "m",
    Seconds => "s",
}

// Exercise 6: a derive macro, in the `ch25-exercises-derive` crate.
pub use ch25_exercises_derive::Getters;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn smallest_finds_the_minimum() {
        assert_eq!(smallest!(4), 4);
        assert_eq!(smallest!(4, 2, 9, 3), 2);
        assert_eq!(smallest!(2.5, -1.0, 0.0,), -1.0);
        assert_eq!(smallest!("pier", "harbour", "quay"), "harbour");
    }

    #[test]
    fn smallest_evaluates_each_argument_once() {
        let mut calls = 0;
        let mut next = || {
            calls += 1;
            calls
        };
        assert_eq!(smallest!(next(), next(), next()), 1);
        assert_eq!(calls, 3);
    }

    #[test]
    fn strings_makes_owned_strings() {
        let empty: Vec<String> = strings![];
        assert!(empty.is_empty());
        let words: Vec<String> = strings!["fog", "harbour",];
        assert_eq!(words, vec![String::from("fog"), String::from("harbour")]);
    }

    #[test]
    fn set_collects_unique_values() {
        let tides = set! {"high", "low", "high"};
        assert_eq!(tides, HashSet::from(["high", "low"]));
        let empty: HashSet<i32> = set! {};
        assert!(empty.is_empty());
    }

    #[test]
    fn count_is_a_constant() {
        const N: usize = count!(a b c d);
        let array = [0u8; count!(x y z)];
        assert_eq!(N, 4);
        assert_eq!(array.len(), 3);
        assert_eq!(count!(), 0);
    }

    #[test]
    fn units_add_and_show() {
        let total = Metres(1.5) + Metres(2.0);
        assert_eq!(total, Metres(3.5));
        assert_eq!(total.show(), "3.5 m");
        assert_eq!(Seconds(10.0).show(), "10 s");
        assert_eq!(<Metres as Unit>::SYMBOL, "m");
    }

    #[derive(Getters)]
    struct Ship {
        name: String,
        tonnes: u32,
    }

    #[derive(Getters)]
    struct Boxed<T> {
        inner: T,
    }

    #[test]
    fn getters_return_references() {
        let ship = Ship {
            name: String::from("Kittiwake"),
            tonnes: 1200,
        };
        assert_eq!(ship.name(), "Kittiwake");
        assert_eq!(*ship.tonnes(), 1200);
        let boxed = Boxed { inner: [1, 2] };
        assert_eq!(boxed.inner(), &[1, 2]);
    }
}
