use std::fs;

fn parse_settings(text: &str) -> Vec<(&str, &str)> {
    let mut settings = Vec::new();
    for line in text.lines() {
        if let Some((key, value)) = line.split_once('=') {
            settings.push((key.trim(), value.trim()));
        }
    }
    settings
}

fn load(path: &str) -> Vec<(&str, &str)> {
    let text = fs::read_to_string(path).unwrap_or_default();
    parse_settings(&text)
}

fn main() {
    println!("{:?}", load("settings.txt"));
}
