struct Point {
    x: i32,
    y: i32,
}

enum Message {
    Quit,
    Move(Point),
    Write(String),
    Colour(u8, u8, u8),
}

fn describe(message: &Message) -> String {
    match message {
        Message::Quit => String::from("quit"),
        Message::Move(Point { x: 0, y }) => format!("move vertically to {y}"),
        Message::Move(Point { x, y }) if x == y => format!("move diagonally to {x}"),
        Message::Move(Point { x, .. }) => format!("move to column {x}"),
        Message::Write(text) if text.is_empty() => String::from("write nothing"),
        Message::Write(text) => format!("write {} bytes", text.len()),
        Message::Colour(r, _, _) if *r > 200 => String::from("a reddish colour"),
        Message::Colour(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
    }
}

fn summarise(values: &[i32]) -> String {
    match values {
        [] => String::from("empty"),
        [only] => format!("just {only}"),
        [first, second] => format!("{first} then {second}"),
        [first, .., last] => format!("{first} ... {last} ({} values)", values.len()),
    }
}

fn main() {
    let messages = [
        Message::Quit,
        Message::Move(Point { x: 0, y: 7 }),
        Message::Move(Point { x: 3, y: 3 }),
        Message::Move(Point { x: 5, y: 1 }),
        Message::Write(String::new()),
        Message::Write(String::from("ahoy")),
        Message::Colour(255, 99, 71),
        Message::Colour(0, 128, 0),
    ];
    for message in &messages {
        println!("{}", describe(message));
    }

    for values in [&[][..], &[4], &[4, 9], &[4, 9, 2, 7]] {
        println!("{}", summarise(values));
    }

    let Point { x: across, y: down } = Point { x: 2, y: 8 };
    println!("across {across}, down {down}");
}
