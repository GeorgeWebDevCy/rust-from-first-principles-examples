use std::fmt::Display;

trait Describe {
    fn describe(&self) -> String;
}

impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        self.to_string()
    }
}

impl Describe for i32 {
    fn describe(&self) -> String {
        format!("the number {self}")
    }
}

fn main() {}
