//! Building strings, changing case, and returning text that may or may not be new.
use std::borrow::Cow;
use std::fmt::Write;

/// `text` with every run of white space replaced by one space. Most text needs no
/// change, and then nothing is allocated: the result borrows `text`.
fn collapse_spaces(text: &str) -> Cow<'_, str> {
    let needs_work = text
        .split(' ')
        .any(|part| part.is_empty() || part.contains(char::is_whitespace));
    if !needs_work {
        return Cow::Borrowed(text);
    }
    Cow::Owned(text.split_whitespace().collect::<Vec<&str>>().join(" "))
}

fn main() {
    // Growing a `String`: push a char, push_str a &str, or write! formatted text.
    let mut line = String::with_capacity(32);
    line.push('[');
    line.push_str("fog");
    write!(line, " x{}", 3).unwrap();
    line += "]";
    println!("{line} (len {}, capacity {})", line.len(), line.capacity());

    // `+` takes the left String by value and appends a &str.
    let greeting = String::from("Hello, ");
    let name = String::from("Ada");
    let message = greeting + &name + "!";
    println!("{message}");

    // `format!` borrows everything; `join` and `concat` combine many pieces.
    let parts = ["fog", "ships", "gulls"];
    let summary = format!("{name} saw {}", parts.join(", "));
    println!("{summary}");
    println!("{}", parts.concat());
    println!("{}", "-".repeat(12));

    // Case changes work on whole strings, because one char can become several.
    println!("{}", "straße".to_uppercase());
    println!("{}", "ΟΔΥΣΣΕΥΣ".to_lowercase());
    let city = "İstanbul";
    println!(
        "{city}: {} chars; lower-cased, {} chars",
        city.chars().count(),
        city.to_lowercase().chars().count()
    );
    println!(
        "eq_ignore_ascii_case: {}, {}",
        "FOG".eq_ignore_ascii_case("fog"),
        "STRASSE".eq_ignore_ascii_case("straße")
    );

    // `Cow`: borrowed when nothing changed, owned when something did.
    for text in ["fog over the harbour", "fog  over\tthe   harbour"] {
        match collapse_spaces(text) {
            Cow::Borrowed(same) => println!("unchanged: {same:?}"),
            Cow::Owned(new) => println!("rebuilt:   {new:?}"),
        }
    }

    // `replace` and friends always build a new String.
    let fixed = "colour, harbour".replace("our", "or");
    println!("{fixed}");
}
