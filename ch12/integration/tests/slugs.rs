use ch12_integration::slugify;

#[test]
fn punctuation_and_spaces_become_single_hyphens() {
    assert_eq!(
        slugify("Rust: From First Principles!"),
        "rust-from-first-principles"
    );
    assert_eq!(slugify("  fog --- ships  "), "fog-ships");
}

#[test]
fn nothing_to_slug() {
    assert_eq!(slugify("?!"), "");
}
