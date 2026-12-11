//! Formatting text in columns, and the text the operating system hands you.
use std::ffi::{OsStr, OsString};
use std::path::Path;

fn main() {
    // Width, alignment, fill and precision.
    let rows = [("fog", 3, 0.5), ("harbour", 12, 0.125), ("ships", 7, 1.0)];
    for (word, count, share) in rows {
        println!("|{word:<8}|{count:>4}|{share:>6.2}|{word:*^9}|");
    }

    // Widths come from variables too.
    let width = 6;
    println!("[{:>width$}] [{:>1$}] [{:.*}]", 42, 5, 3, 1.0 / 3.0);

    // Padding counts chars, not the columns a terminal draws.
    for word in ["cafe", "café", "cafe\u{301}", "咖啡"] {
        println!("[{word:<6}] {} chars", word.chars().count());
    }

    // Debug formatting escapes what it can't show plainly.
    println!("{:?}", "tab\there, quote\" and \u{7}");

    // Paths and OS strings need not be UTF-8, so converting them can fail.
    let path = Path::new("books/rust/ch19.md");
    println!("file name: {:?}", path.file_name());
    println!("extension: {:?}", path.extension().and_then(OsStr::to_str));
    println!("as text: {}", path.display());
    let os: OsString = OsString::from("notes.txt");
    match os.into_string() {
        Ok(text) => println!("valid Unicode: {text}"),
        Err(original) => println!("not Unicode: {}", original.to_string_lossy()),
    }
}
