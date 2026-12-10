#[derive(Debug, Clone, PartialEq)]
struct Book {
    title: String,
    author: String,
    pages: u32,
    in_print: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Rgb(u8, u8, u8);

#[derive(Debug, Clone, Copy)]
struct Metres(f64);

#[derive(Debug)]
struct Unknown;

fn make_book(title: &str, author: &str, pages: u32) -> Book {
    Book {
        title: title.to_string(),
        author: author.to_string(),
        pages,
        in_print: true,
    }
}

fn main() {
    let mut book = make_book("Lighthouse Keeping", "A. Keeper", 212);
    book.pages += 8;
    println!("{} by {}, {} pages", book.title, book.author, book.pages);

    let second = Book {
        title: String::from("The Fog"),
        ..book.clone()
    };
    println!("{second:?}");
    println!("same book? {}", book == second);

    let orange = Rgb(255, 165, 0);
    let Rgb(red, green, _) = orange;
    println!("{orange:?}: red {red}, green {green}, blue {}", orange.2);

    let height = Metres(8.5);
    println!("{} metres; {:?}", height.0, Unknown);

    println!("{book:#?}");
}
