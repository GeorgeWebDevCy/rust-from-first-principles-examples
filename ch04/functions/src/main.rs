use std::env;
use std::process;

fn main() {
    greet("Ada");
    println!("7 squared is {}", square(7));
    println!(
        "{:?} {:?}",
        first_negative(&[4, 8, -3, 5]),
        first_negative(&[1, 2])
    );
    println!("{} {} {}", percent(-20), percent(55), percent(130));

    let input = env::args().nth(1).unwrap_or(String::from("12"));
    let n: u32 = match input.parse() {
        Ok(n) => n,
        Err(_) => fail("expected a whole number"),
    };
    println!("parsed {n}");
}

fn greet(name: &str) {
    println!("Hello, {name}!");
}

fn square(x: i64) -> i64 {
    x * x
}

fn first_negative(values: &[i32]) -> Option<usize> {
    for (i, &value) in values.iter().enumerate() {
        if value < 0 {
            return Some(i);
        }
    }
    None
}

fn percent(value: i32) -> i32 {
    if value < 0 {
        return 0;
    }
    if value > 100 {
        return 100;
    }
    value
}

fn fail(message: &str) -> ! {
    eprintln!("error: {message}");
    process::exit(1);
}
