mod bank {
    pub struct Account {
        pub owner: String,
        balance: i64,
    }

    impl Account {
        pub fn open(owner: &str) -> Self {
            Self {
                owner: owner.to_string(),
                balance: 0,
            }
        }
    }
}

fn main() {
    let account = bank::Account {
        owner: String::from("Ada"),
        balance: 1_000_000,
    };
    println!("{}", account.owner);
}