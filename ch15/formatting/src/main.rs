//! `Display` and `Debug` written by hand, and how they work with format options.
use std::fmt;

/// An amount of money in cents, shown as euros.
#[derive(Debug, Clone, Copy)]
struct Money {
    cents: i64,
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        let cents = self.cents.unsigned_abs();
        // Build the text first, then let `pad` apply any width and alignment.
        let text = format!("{sign}€{}.{:02}", cents / 100, cents % 100);
        f.pad(&text)
    }
}

/// A point that respects the caller's precision, such as `{:.1}`.
struct Point {
    x: f64,
    y: f64,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match f.precision() {
            Some(digits) => write!(f, "({:.*}, {:.*})", digits, self.x, digits, self.y),
            None => write!(f, "({}, {})", self.x, self.y),
        }
    }
}

/// A login whose password must never appear in logs, even in `{:?}`.
struct Credentials {
    user: String,
    password: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("user", &self.user)
            .field("password", &"********")
            .finish()
    }
}

impl Credentials {
    fn check(&self, attempt: &str) -> bool {
        self.password == attempt
    }
}

#[allow(dead_code)] // the fields are only read by the derived `Debug`
#[derive(Debug)]
struct Order {
    id: u32,
    items: Vec<&'static str>,
    total: Money,
}

fn main() {
    let price = Money { cents: 1999 };
    let refund = Money { cents: -250 };
    println!("{price} and {refund}");
    println!("[{price:>10}] [{price:<10}] [{price:^10}]");

    let p = Point {
        x: 1.0 / 3.0,
        y: 2.5,
    };
    println!("{p} {p:.2} {p:.0}");

    let login = Credentials {
        user: String::from("ada"),
        password: String::from("lumen-42"),
    };
    println!("{login:?}");
    println!("password ok? {}", login.check("lumen-42"));

    let order = Order {
        id: 7,
        items: vec!["fog lamp", "rope"],
        total: price,
    };
    println!("{order:?}");
    println!("{order:#?}");
}
