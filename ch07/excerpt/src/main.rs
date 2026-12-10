#[derive(Debug)]
struct Excerpt<'a> {
    text: &'a str,
    line: usize,
}

impl<'a> Excerpt<'a> {
    fn first_word(&self) -> &'a str {
        self.text.split_whitespace().next().unwrap_or("")
    }
}

fn find_line<'a>(text: &'a str, word: &str) -> Option<Excerpt<'a>> {
    for (i, line) in text.lines().enumerate() {
        if line.contains(word) {
            return Some(Excerpt {
                text: line,
                line: i + 1,
            });
        }
    }
    None
}

fn main() {
    let poem = String::from("The keeper counts the ships.\nThe fog comes in.\nThe gulls go on.");

    let found = find_line(&poem, "fog");
    println!("{found:?}");
    println!("{:?}", find_line(&poem, "whale"));

    let word = match find_line(&poem, "gulls") {
        Some(excerpt) => {
            println!("line {}: {}", excerpt.line, excerpt.text);
            excerpt.first_word()
        }
        None => "",
    };
    println!("first word of that line: {word}");
}
