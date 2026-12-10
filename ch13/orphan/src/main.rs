//! Coherence and the orphan rule: what you may implement, and the newtype way around it.
use std::fmt;

/// A local trait may be implemented for foreign types, such as `str` and `Vec<T>`.
trait Shout {
    fn shout(&self) -> String;
}

impl Shout for str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
}

impl<T: fmt::Debug> Shout for Vec<T> {
    fn shout(&self) -> String {
        format!("{} ITEMS: {self:?}!", self.len())
    }
}

/// A blanket implementation: every type that implements `Display` gets `Describe`.
trait Describe {
    fn describe(&self) -> String;
}

impl<T: fmt::Display> Describe for T {
    fn describe(&self) -> String {
        let text = self.to_string();
        format!("{text:?}, length {}", text.chars().count())
    }
}

/// A newtype: a local type wrapping a foreign one, so that a foreign trait
/// (`Display`) can be implemented for it.
struct Csv(Vec<String>);

impl fmt::Display for Csv {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0.join(","))
    }
}

fn main() {
    println!("{}", "fog ahead".shout());
    println!("{}", vec![1, 2, 3].shout());

    println!("{}", 3.25_f64.describe());
    println!("{}", 'λ'.describe());

    let row = Csv(vec![
        String::from("fog"),
        String::from("ships"),
        String::from("gulls"),
    ]);
    println!("{row}");
    // Csv implements Display, so the blanket implementation applies to it too.
    println!("{}", row.describe());
}
