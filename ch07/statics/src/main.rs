const GREETING: &str = "Hello";
static VERSION: &str = "0.7";

fn plural(count: u32) -> &'static str {
    match count {
        0 => "nothing",
        1 => "one thing",
        _ => "many things",
    }
}

fn main() {
    let name: &'static str = "Lumen";
    println!("{GREETING} from {name} {VERSION}");
    println!("{}, {}, {}", plural(0), plural(1), plural(7));

    let owned = String::from("a String's text is not 'static");
    let borrowed: &str = &owned;
    println!("{borrowed}");
}
