//! Turning data into text and back with serde: JSON and TOML.
use serde::{Deserialize, Serialize};

/// Settings for a reading app. Each derive generates the code that converts it.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
struct Settings {
    font_size: u32,
    theme: Theme,
    /// Missing from the file means "no limit".
    daily_goal: Option<u32>,
    /// Missing from the file means an empty list.
    #[serde(default)]
    recent_books: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Theme {
    Light,
    Dark,
}

fn main() {
    let settings = Settings {
        font_size: 14,
        theme: Theme::Dark,
        daily_goal: Some(30),
        recent_books: vec![String::from("Moby-Dick")],
    };

    // To JSON and back.
    let json = serde_json::to_string_pretty(&settings).unwrap();
    println!("{json}");
    let back: Settings = serde_json::from_str(&json).unwrap();
    println!("round trip equal: {}", back == settings);

    // To TOML, the format of Cargo.toml.
    let toml_text = toml::to_string(&settings).unwrap();
    print!("{toml_text}");

    // Missing optional fields get their defaults.
    let minimal: Settings = toml::from_str("font-size = 12\ntheme = \"light\"\n").unwrap();
    println!("{minimal:?}");

    // Bad input is an error that says where and why.
    for input in [
        r#"{"font-size": 12, "theme": "sepia"}"#,
        r#"{"font-size": "big", "theme": "dark"}"#,
        r#"{"theme": "dark"}"#,
    ] {
        match serde_json::from_str::<Settings>(input) {
            Ok(settings) => println!("parsed {settings:?}"),
            Err(error) => println!("error: {error}"),
        }
    }

    // Untyped JSON, for data whose shape you don't know in advance.
    let value: serde_json::Value = serde_json::from_str(r#"{"a": [1, 2, {"b": null}]}"#).unwrap();
    println!("a[2].b is null: {}", value["a"][2]["b"].is_null());
}
