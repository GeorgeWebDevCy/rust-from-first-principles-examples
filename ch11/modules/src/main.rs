mod library {
    pub mod catalogue {
        #[derive(Debug)]
        pub struct Book {
            pub title: String,
            year: u16,
        }

        impl Book {
            pub fn new(title: &str, year: u16) -> Book {
                Book {
                    title: title.to_string(),
                    year: super::checks::plausible_year(year),
                }
            }

            pub fn year(&self) -> u16 {
                self.year
            }
        }

        #[derive(Debug)]
        pub enum Format {
            Paperback,
            Hardcover,
            Ebook,
        }
    }

    mod checks {
        pub(super) fn plausible_year(year: u16) -> u16 {
            year.clamp(1450, 2100)
        }
    }

    pub mod loans {
        use super::catalogue::Book;

        pub fn lend(book: &Book, to: &str) -> String {
            format!("{} ({}) lent to {to}", book.title, book.year())
        }

        pub(crate) fn fine(days_late: u32) -> u32 {
            crate::pricing::cents_per_day() * days_late
        }
    }

    pub use catalogue::{Book, Format};
}

mod pricing {
    pub fn cents_per_day() -> u32 {
        20
    }
}

use library::loans::{self, lend};
use library::{Book, Format};

fn main() {
    let book = Book::new("The Lighthouse Keeper", 2026);
    println!("{}", lend(&book, "Ada"));

    let old = Book::new("A Very Old Book", 1200);
    println!("{} is dated {}", old.title, old.year());

    let formats = [Format::Paperback, Format::Hardcover, Format::Ebook];
    println!("formats: {formats:?}");

    println!("fine: {} cents", loans::fine(3));
    let full = library::catalogue::Book::new("Full Paths", 1999);
    println!("{}", full.title);
}
