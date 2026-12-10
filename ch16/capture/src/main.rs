//! Closure syntax, and the three ways a closure can capture its environment.
use std::mem::size_of_val;

struct Settings {
    name: String,
    retries: u32,
}

fn main() {
    // A closure is an anonymous function that can use the variables around it.
    let double = |x: i32| x * 2;
    let add = |a, b| a + b; // types inferred from the call below
    let square_plus_one = |x: i32| -> i32 {
        let y = x * x;
        y + 1
    };
    println!("{} {} {}", double(21), add(2, 3), square_plus_one(4));

    // By shared reference: the closure only reads `limit`.
    let limit = 10;
    let is_big = |x: i32| x > limit;
    println!("is_big(12)? {}  limit is still {limit}", is_big(12));

    // By mutable reference: the closure changes `count`, so it must be `mut`.
    let mut count = 0;
    let mut tick = || count += 1;
    tick();
    tick();
    println!("count = {count}");

    // By value: the body gives `name` away, so the closure must own it.
    let name = String::from("lumen");
    let give_back = || name;
    let taken = give_back();
    println!("taken = {taken}");

    // `move` takes ownership of everything the closure uses, even if it only reads.
    let greeting = String::from("hello");
    let shout = move || greeting.to_uppercase();
    println!("{}", shout());

    // Moving a `Copy` value copies it: the closure changes its own copy.
    let mut total = 5;
    let mut add_to_total = move |x: i32| {
        total += x;
        total
    };
    println!(
        "{} {}  outer total is still {total}",
        add_to_total(1),
        add_to_total(1)
    );

    // A closure captures only the fields it uses.
    let mut settings = Settings {
        name: String::from("fog"),
        retries: 3,
    };
    let mut retry_more = || settings.retries += 1;
    let label = &settings.name; // fine: the closure borrows only `settings.retries`
    retry_more();
    println!("{label}: {} retries", settings.retries);

    // A closure is a struct holding its captures.
    println!(
        "sizes: double {}, is_big {}, shout {}",
        size_of_val(&double),
        size_of_val(&is_big),
        size_of_val(&shout)
    );
}
