//! `Fn`, `FnMut` and `FnOnce`: what a function asks for when it takes a closure,
//! and how to return one.

/// Calls `f` twice. An `Fn` closure only reads what it captures, so calling it
/// any number of times is fine.
fn twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}

/// Calls `f` once for each word. An `FnMut` closure may change what it captures,
/// so the parameter must be `mut`. The words borrow from `text`, for `'t`, so the
/// closure may keep them.
fn for_each_word<'t, F: FnMut(&'t str)>(text: &'t str, mut f: F) {
    for word in text.split_whitespace() {
        f(word);
    }
}

/// Calls `f` exactly once, so any closure will do, even one that gives away
/// what it captured.
fn run_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn square(x: i32) -> i32 {
    x * x
}

/// A function pointer type: a plain function, or a closure that captures nothing.
fn apply_all(functions: &[fn(i32) -> i32], x: i32) -> Vec<i32> {
    let mut results = Vec::new();
    for f in functions {
        results.push(f(x));
    }
    results
}

/// Closures of different types in one list: trait objects.
fn run_stages(stages: &[Box<dyn Fn(i32) -> i32>], x: i32) -> i32 {
    let mut value = x;
    for stage in stages {
        value = stage(value);
    }
    value
}

/// Returns a closure. `move` makes it own `n`, which would otherwise be a
/// reference to a parameter that's gone once the function returns.
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

/// Returns a closure that keeps state between calls.
fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

/// Returns one of several closures, chosen at run time.
fn operation(name: &str) -> Option<Box<dyn Fn(i64, i64) -> i64>> {
    match name {
        "add" => Some(Box::new(|a, b| a + b)),
        "max" => Some(Box::new(|a, b| a.max(b))),
        "pow" => Some(Box::new(|a, b| a.pow(b as u32))),
        _ => None,
    }
}

fn main() {
    let offset = 10;
    println!("twice: {} {}", twice(|x| x + offset, 1), twice(square, 3));

    let mut longest = "";
    for_each_word("fog over the harbour", |word| {
        if word.len() > longest.len() {
            longest = word;
        }
    });
    println!("longest word: {longest}");

    let report = String::from("all quiet");
    println!("run_once: {}", run_once(move || report));

    let double = |x| x * 2; // captures nothing, so it coerces to `fn(i32) -> i32`
    println!(
        "apply_all: {:?}",
        apply_all(&[square, double, i32::abs], -4)
    );

    let stages: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(make_adder(1)),
        Box::new(square),
        Box::new(move |x| x - offset),
    ];
    println!("run_stages: {}", run_stages(&stages, 2));

    let add_five = make_adder(5);
    let mut next = make_counter();
    println!(
        "add_five(1) = {}, counter: {} {} {}",
        add_five(1),
        next(),
        next(),
        next()
    );

    for name in ["add", "max", "pow", "mod"] {
        match operation(name) {
            Some(op) => println!("{name}(2, 5) = {}", op(2, 5)),
            None => println!("{name}: unknown operation"),
        }
    }
}
