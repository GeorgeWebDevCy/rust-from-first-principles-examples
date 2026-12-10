// `TryFrom` returns a `Result`; it can't be used as if it were the value.
struct Percent(u8);

impl TryFrom<i32> for Percent {
    type Error = String;

    fn try_from(value: i32) -> Result<Percent, String> {
        if (0..=100).contains(&value) {
            Ok(Percent(value as u8))
        } else {
            Err(format!("{value} is out of range"))
        }
    }
}

fn main() {
    let p: Percent = Percent::try_from(42);
    println!("{}", p.0);
}
