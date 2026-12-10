pub struct Token<'a> {
    pub text: &'a str,
}

pub fn find<'a>(tokens: &[Token<'a>], word: &str) -> Vec<&Token<'a>> {
    let mut found = Vec::new();
    for token in tokens {
        if token.text == word {
            found.push(token);
        }
    }
    found
}

fn main() {
    let tokens = [Token { text: "fog" }];
    println!("{}", find(&tokens, "fog").len());
}
