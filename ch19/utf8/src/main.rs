//! UTF-8: bytes, chars, and cutting text safely.

/// Bytes from outside the program, such as a file, checked before use as text.
fn decode(bytes: &[u8]) {
    match std::str::from_utf8(bytes) {
        Ok(text) => println!("valid UTF-8: {text}"),
        Err(error) => println!(
            "from_utf8: {error}; lossy: {}",
            String::from_utf8_lossy(bytes)
        ),
    }
}

fn main() {
    // Lengths count bytes. Characters take 1 to 4 bytes each.
    for text in ["fog", "café", "€5", "Ὀδυσσεύς", "🦀"] {
        println!(
            "{text:>10}: len {:>2}, chars().count() {}",
            text.len(),
            text.chars().count()
        );
    }

    // The bytes of one character, and the character from its code point.
    let euro = '€';
    let mut buffer = [0u8; 4];
    let encoded = euro.encode_utf8(&mut buffer);
    println!(
        "'€' is U+{:04X}, encoded as {:02X?} ({} bytes)",
        euro as u32,
        encoded.as_bytes(),
        euro.len_utf8()
    );

    // Three views of the same string.
    let word = "naïve";
    println!("bytes: {:?}", word.as_bytes());
    println!("chars: {:?}", word.chars().collect::<Vec<char>>());
    println!(
        "char_indices: {:?}",
        word.char_indices().collect::<Vec<(usize, char)>>()
    );

    // Ranges count bytes, and must fall on character boundaries.
    println!("&word[0..2] = {:?}", &word[0..2]);
    println!("is_char_boundary(3) = {}", word.is_char_boundary(3));
    println!("word.get(0..3) = {:?}", word.get(0..3));
    println!("word.get(0..4) = {:?}", word.get(0..4));

    // The safe way to take the first n characters: find the byte where they end.
    let first_three = match word.char_indices().nth(3) {
        Some((end, _)) => &word[..end],
        None => word,
    };
    println!("first three chars: {first_three:?}");

    // Bytes that aren't UTF-8 are rejected, or replaced with U+FFFD.
    decode(&[b'c', b'a', b'f', 0xE9]); // "café" in Latin-1
    decode("café".as_bytes());

    // Literals: escapes, raw strings and byte strings.
    let escaped = "tab:\t| quote:\" | e-acute:\u{e9}";
    let raw = r#"C:\books\"draft".txt"#;
    let bytes: &[u8; 4] = b"GIF8";
    println!("{escaped}\n{raw}\n{bytes:?}");
}
