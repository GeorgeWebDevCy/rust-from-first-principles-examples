// Calling an async fn gives a future, not the value it will produce.
async fn title() -> String {
    String::from("The Lighthouse")
}

#[tokio::main]
async fn main() {
    let text = title();
    println!("{}", text.len());
}
