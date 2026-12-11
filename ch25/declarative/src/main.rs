//! Declarative macros: rules that match the tokens a macro is given and expand to code.
use std::collections::HashMap;

/// The simplest macro: one rule, one expression.
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

/// Two rules, tried in order: the first that matches wins.
macro_rules! greet {
    () => {
        String::from("Hello!")
    };
    ($name:expr) => {
        format!("Hello, {}!", $name)
    };
}

/// Repetition: `$( ... ),*` matches any number of comma-separated pieces, and the
/// same `$( ... )*` in the expansion repeats once for each.
macro_rules! map {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = HashMap::new();
        $( map.insert($key, $value); )*
        map
    }};
}

/// Recursion: the largest of one or more values.
macro_rules! largest {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let rest = largest!($($rest),+);
        if $x > rest { $x } else { rest }
    }};
}

/// An `ident` fragment names a new item; a `ty` fragment is a type.
macro_rules! newtype {
    ($name:ident, $inner:ty) => {
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        struct $name($inner);

        impl From<$inner> for $name {
            fn from(value: $inner) -> Self {
                $name(value)
            }
        }
    };
}

newtype!(Metres, f64);
newtype!(Seconds, f64);

/// A macro that writes a whole enum, with a list of its variants and their names.
macro_rules! named_enum {
    ($name:ident { $($variant:ident),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        enum $name {
            $($variant),+
        }

        impl $name {
            const ALL: &[$name] = &[$($name::$variant),+];

            fn name(self) -> &'static str {
                match self {
                    $($name::$variant => stringify!($variant)),+
                }
            }
        }
    };
}

named_enum!(Tide {
    Rising,
    High,
    Falling,
    Low
});

fn main() {
    println!("square!(7) = {}", square!(7));
    // The argument is pasted in as one expression, not as text: this is (2 + 3) * (2 + 3).
    println!("square!(2 + 3) = {}", square!(2 + 3));

    println!("{}", greet!());
    println!("{}", greet!("harbour"));

    let ages = map! {
        "Ada" => 36,
        "Grace" => 85,
    };
    let mut names: Vec<_> = ages.keys().collect();
    names.sort();
    println!("map! made {} entries: {names:?}", ages.len());

    println!("largest!(3, 9, 4, 7) = {}", largest!(3, 9, 4, 7));

    let run = Metres::from(400.0);
    let time = Seconds::from(52.5);
    println!("{run:?} in {time:?}: {:.2} m/s", run.0 / time.0);

    for tide in Tide::ALL {
        println!("{tide:?} is called {:?}", tide.name());
    }
}
