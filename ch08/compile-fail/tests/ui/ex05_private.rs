mod units {
    pub struct Percentage(u8);

    impl Percentage {
        pub fn new(value: u8) -> Option<Self> {
            if value <= 100 { Some(Self(value)) } else { None }
        }
    }
}

fn main() {
    let too_much = units::Percentage(250);
    let _ = units::Percentage::new(5);
    let _ = too_much;
}
