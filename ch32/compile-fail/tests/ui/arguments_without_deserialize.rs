// The model's arguments are JSON text; serde can only read them into a type
// that implements Deserialize.
struct Search {
    word: String,
}

fn parse(arguments: &str) -> serde_json::Result<Search> {
    serde_json::from_str(arguments)
}

fn main() {
    let _ = parse(r#"{"word": "fog"}"#).map(|search| search.word);
}
