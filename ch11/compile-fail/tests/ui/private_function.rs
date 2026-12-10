mod pricing {
    fn cents_per_day() -> u32 {
        20
    }
}

fn main() {
    println!("{}", pricing::cents_per_day());
}
