fn main() {
    let a = String::from("lighthouse");
    let b = a;
    println!("b = {b}");

    let c = b.clone();
    println!("b = {b}, c = {c}");

    let length = measure(c);
    println!("length = {length}");

    let greeting = make_greeting("Ada");
    println!("{greeting}");

    let (greeting, bytes) = measure_and_return(greeting);
    println!("{greeting} has {bytes} bytes");
}

fn measure(text: String) -> usize {
    text.len()
}

fn make_greeting(name: &str) -> String {
    format!("Hello, {name}!")
}

fn measure_and_return(text: String) -> (String, usize) {
    let bytes = text.len();
    (text, bytes)
}
