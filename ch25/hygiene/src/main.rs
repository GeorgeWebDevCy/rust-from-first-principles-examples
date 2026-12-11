//! Hygiene, `$crate` and the macros the standard library builds on.
use ch25_hygiene::{Tally, check};

/// Adds `$e` twice to a starting value of its own, which it calls `total`.
macro_rules! add_twice {
    ($e:expr) => {{
        let total = 100;
        total + $e + $e
    }};
}

/// Declares a variable whose name the caller chooses.
macro_rules! declare {
    ($name:ident = $value:expr) => {
        let $name = $value;
    };
}

/// Shows an expression's source text and its value, like a quieter `dbg!`.
macro_rules! show {
    ($e:expr) => {
        println!("{} = {:?}", stringify!($e), $e)
    };
}

fn main() {
    // The macro's `total` and this `total` are different variables: the `total` passed
    // in is the caller's, even though the macro declares a `total` of its own.
    let total = 1;
    println!("add_twice!(total) = {}", add_twice!(total));

    // A name passed in as an argument belongs to the caller, so it can be declared.
    declare!(tide = "rising");
    println!("tide = {tide}");

    let (x, y) = (2, 1);
    show!(x + y * 10);
    show!("harbour".len());
    show!([3, 1, 2].iter().max());

    let mut tally = Tally::default();
    check!(tally, "harbour".len() == 7);
    check!(tally, "fog".starts_with('f'));
    check!(tally, x < y);
    println!("{tally:?}");

    // Macros from the standard library that other macros build on.
    println!(
        "{}:{} in {}",
        file!().replace('\\', "/"),
        line!(),
        module_path!()
    );
    println!("{}", concat!("built ", "at ", "compile ", "time: ", 42));
}
