enum Message {
    Quit,
    Write(String),
}

fn main() {
    let message = Message::Write(String::from("ahoy"));
    match message {
        Message::Write(text) => println!("{text}"),
        Message::Quit => println!("quit"),
    }
    if let Message::Write(again) = message {
        println!("{again}");
    }
}
