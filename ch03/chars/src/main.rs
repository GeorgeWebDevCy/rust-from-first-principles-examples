fn main() {
    let ready = true;
    let done: bool = !ready;
    println!("{ready} {done} {}", ready && !done);

    let letter = 'é';
    let euro = '€';
    println!(
        "{letter}: U+{:04X}, {} bytes in UTF-8",
        letter as u32,
        letter.len_utf8()
    );
    println!(
        "{euro}: U+{:04X}, {} bytes in UTF-8",
        euro as u32,
        euro.len_utf8()
    );
    println!(
        "a char value is always {} bytes",
        std::mem::size_of::<char>()
    );
    println!(
        "'A' as u32 = {}, b'A' = {}, 97u8 as char = {}",
        'A' as u32, b'A', 97u8 as char
    );
    println!("{} {}", letter.is_alphabetic(), '7'.to_digit(10).unwrap());

    let word = "héllo";
    println!(
        "{word}: {} bytes, {} chars",
        word.len(),
        word.chars().count()
    );
}
