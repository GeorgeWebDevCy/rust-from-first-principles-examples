struct Label {
    text: String,
}

impl Label {
    fn name(&self, _prefix: &str) -> &str {
        &self.text
    }
}

fn trim_both(s: &str) -> &str {
    s.trim()
}

fn join(a: &str, b: &str) -> String {
    format!("{a}{b}")
}

fn get(v: &[String], i: usize) -> &String {
    &v[i]
}

fn main() {
    let words = vec![String::from("fog")];
    let label = Label {
        text: String::from("north"),
    };
    println!(
        "{} {} {} {}",
        trim_both(" a "),
        join("b", "c"),
        get(&words, 0),
        label.name("x")
    );
}
