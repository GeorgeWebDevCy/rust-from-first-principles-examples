//! Chapter 11 exercises, with tests. Exercise 4 (semantic versioning) has no code.

/// Exercise 1: a module with a public interface and private details.
pub mod temperature {
    const FAHRENHEIT_OFFSET: f64 = 32.0;

    /// Converts degrees Celsius to degrees Fahrenheit, rounded to one decimal place.
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        round_to_tenth(celsius * 9.0 / 5.0 + FAHRENHEIT_OFFSET)
    }

    /// Converts degrees Fahrenheit to degrees Celsius, rounded to one decimal place.
    pub fn to_celsius(fahrenheit: f64) -> f64 {
        round_to_tenth((fahrenheit - FAHRENHEIT_OFFSET) * 5.0 / 9.0)
    }

    fn round_to_tenth(value: f64) -> f64 {
        (value * 10.0).round() / 10.0
    }
}

/// Exercise 2: a flat public interface over private modules.
pub mod shop {
    mod inventory {
        #[derive(Debug, PartialEq)]
        pub struct Item {
            pub name: String,
            pub cents: u32,
        }
    }

    mod pricing {
        use super::Item;

        pub fn with_tax(item: &Item, percent: u32) -> u32 {
            item.cents + item.cents * percent / 100
        }
    }

    pub use inventory::Item;
    pub use pricing::with_tax;
}

/// Exercise 3: `pub(super)` and `pub(crate)`.
pub mod bank {
    #[derive(Debug)]
    pub struct Account {
        balance: i64,
        history: Vec<String>,
    }

    impl Account {
        pub fn new() -> Self {
            Account {
                balance: 0,
                history: Vec::new(),
            }
        }

        pub fn deposit(&mut self, cents: i64) {
            self.balance += cents;
            self.history.push(audit::entry("deposit", cents));
        }

        pub fn balance(&self) -> i64 {
            self.balance
        }

        pub(crate) fn history(&self) -> &[String] {
            &self.history
        }
    }

    impl Default for Account {
        fn default() -> Self {
            Self::new()
        }
    }

    mod audit {
        pub(super) fn entry(action: &str, cents: i64) -> String {
            format!("{action} {cents}")
        }
    }
}

/// Exercise 3: a statement, built from the crate-visible history.
pub fn statement(account: &bank::Account) -> String {
    let mut lines = account.history().to_vec();
    lines.push(format!("balance {}", account.balance()));
    lines.join("\n")
}

/// Exercise 5: documentation with a tested example.
///
/// Returns whether `text` reads the same forwards and backwards, ignoring case,
/// spaces and punctuation.
///
/// ```
/// use ch11_exercises::is_palindrome;
///
/// assert!(is_palindrome("Never odd or even"));
/// assert!(!is_palindrome("Lumen"));
/// ```
pub fn is_palindrome(text: &str) -> bool {
    let letters: Vec<char> = text
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    let mut reversed = letters.clone();
    reversed.reverse();
    letters == reversed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_1() {
        assert_eq!(temperature::to_fahrenheit(37.0), 98.6);
        assert_eq!(temperature::to_celsius(212.0), 100.0);
    }

    #[test]
    fn exercise_2() {
        let item = shop::Item {
            name: String::from("lamp"),
            cents: 2000,
        };
        assert_eq!(shop::with_tax(&item, 19), 2380);
    }

    #[test]
    fn exercise_3() {
        let mut account = bank::Account::new();
        account.deposit(500);
        account.deposit(250);
        assert_eq!(account.balance(), 750);
        assert_eq!(account.history(), ["deposit 500", "deposit 250"]);
        assert_eq!(statement(&account), "deposit 500\ndeposit 250\nbalance 750");
    }

    #[test]
    fn exercise_5() {
        assert!(is_palindrome(""));
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
        assert!(!is_palindrome("ab"));
    }
}
