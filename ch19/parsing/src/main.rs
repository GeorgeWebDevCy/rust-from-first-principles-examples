//! Taking text apart: searching, splitting, trimming and parsing.

/// One setting from a line like `width = 80`, or `None` for a blank line or a comment.
fn setting(line: &str) -> Option<Result<(&str, u32), String>> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let Some((key, value)) = line.split_once('=') else {
        return Some(Err(format!("no '=' in {line:?}")));
    };
    let value = value.trim();
    Some(
        value
            .parse::<u32>()
            .map(|number| (key.trim(), number))
            .map_err(|error| format!("{value:?}: {error}")),
    )
}

fn main() {
    let text = "  The fog lifts. The ships go out.  ";

    // Searching returns byte positions, which are always character boundaries.
    let trimmed = text.trim();
    println!("trimmed: {trimmed:?}");
    println!("find(\"The\") = {:?}", trimmed.find("The"));
    println!("rfind(\"The\") = {:?}", trimmed.rfind("The"));
    println!(
        "find(char::is_uppercase) = {:?}",
        trimmed.find(char::is_uppercase)
    );
    println!("contains(\"ships\") = {}", trimmed.contains("ships"));
    println!("matches of \"he\": {}", trimmed.matches("he").count());

    // Splitting: on a pattern, on white space, into lines, or once.
    let sentences: Vec<&str> = trimmed
        .split(". ")
        .map(|s| s.trim_end_matches('.'))
        .collect();
    println!("sentences: {sentences:?}");
    println!("words: {}", trimmed.split_whitespace().count());
    println!(
        "splitn(3, ' '): {:?}",
        trimmed.splitn(3, ' ').collect::<Vec<_>>()
    );
    println!("split_once(' '): {:?}", trimmed.split_once(' '));
    println!(
        "split on two chars: {:?}",
        "a,b;c".split([',', ';']).collect::<Vec<_>>()
    );

    // Prefixes and suffixes.
    let file = "chapter-19.md";
    println!("strip_suffix: {:?}", file.strip_suffix(".md"));
    println!("strip_prefix: {:?}", file.strip_prefix("chapter-"));
    println!(
        "number: {:?}",
        file.strip_prefix("chapter-")
            .and_then(|rest| rest.strip_suffix(".md"))
            .map(str::parse::<u32>)
    );

    // Parsing a small settings file, line by line.
    let config = "# display\nwidth = 80\n\nheight=24\ncolour = blue\ndepth\n";
    for (number, line) in config.lines().enumerate() {
        match setting(line) {
            Some(Ok((key, value))) => println!("line {}: {key} = {value}", number + 1),
            Some(Err(error)) => println!("line {}: error: {error}", number + 1),
            None => {}
        }
    }
}
