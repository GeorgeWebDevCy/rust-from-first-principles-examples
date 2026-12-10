mod library {
    pub(super) fn open() -> &'static str {
        "open"
    }

    pub mod loans {
        pub fn lend() -> &'static str {
            super::super::super::open()
        }
    }
}

fn main() {
    println!("{}", library::loans::lend());
}
