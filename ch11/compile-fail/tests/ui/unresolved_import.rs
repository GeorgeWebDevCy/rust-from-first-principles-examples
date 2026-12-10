mod library {
    pub mod catalogue {
        pub struct Book;
    }
}

use library::Book;

fn main() {
    let _book = Book;
}
