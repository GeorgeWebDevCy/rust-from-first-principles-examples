mod library {
    mod checks {
        pub fn plausible_year(year: u16) -> u16 {
            year.clamp(1450, 2100)
        }
    }
}

fn main() {
    println!("{}", library::checks::plausible_year(1200));
}
