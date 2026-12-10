mod bank {
    #[derive(Debug)]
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

        pub fn balance(&self) -> i64 {
            self.balance
        }

        pub fn deposit(&mut self, amount: i64) -> Result<(), String> {
            if amount <= 0 {
                return Err(format!("cannot deposit {amount}"));
            }
            self.balance += amount;
            Ok(())
        }

        pub fn withdraw(&mut self, amount: i64) -> Result<(), String> {
            if amount <= 0 || amount > self.balance {
                return Err(format!(
                    "cannot withdraw {amount} from a balance of {}",
                    self.balance
                ));
            }
            self.balance -= amount;
            Ok(())
        }
    }
}

use bank::Account;

fn main() {
    let mut account = Account::open("Ada");
    println!("{:?}", account.deposit(100));
    println!("{:?}", account.withdraw(30));
    println!("{:?}", account.withdraw(500));
    println!("{:?}", account.deposit(-5));
    println!("{} has {}", account.owner, account.balance());
}
