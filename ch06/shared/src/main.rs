fn main() {
    let title = String::from("Lighthouse Keeping");
    let r1 = &title;
    let r2 = &title;
    println!("{r1} / {r2} / {title}");
    println!(
        "{} characters, first word {:?}",
        char_count(&title),
        first_word(r1)
    );

    let n = 42;
    let rn = &n;
    let copied = rn;
    println!("{} {} {copied}", *rn + 1, rn + 1);

    let words = vec![String::from("fog"), String::from("ships")];
    let longest = longest_len(&words);
    println!("longest word has {longest} bytes; still have {words:?}");
}

fn char_count(text: &str) -> usize {
    text.chars().count()
}

fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

fn longest_len(words: &[String]) -> usize {
    let mut longest = 0;
    for word in words {
        if word.len() > longest {
            longest = word.len();
        }
    }
    longest
}
