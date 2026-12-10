struct Book {
    title: String,
    pages: u32,
}

fn main() {
    let book = Book {
        title: String::from("The Fog"),
    };
    println!("{} {}", book.title, book.pages);
}
