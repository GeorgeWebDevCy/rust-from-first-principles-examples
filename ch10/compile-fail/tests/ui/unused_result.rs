#![deny(unused_must_use)]

fn save(text: &str) -> Result<(), String> {
    if text.is_empty() {
        return Err(String::from("nothing to save"));
    }
    Ok(())
}

fn main() {
    save("");
    println!("saved");
}
