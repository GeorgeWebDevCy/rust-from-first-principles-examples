// A closure that consumes its capture is only `FnOnce`; this function wants `Fn`.
fn call_twice<F: Fn() -> String>(f: F) -> String {
    f() + &f()
}

fn main() {
    let name = String::from("lumen");
    println!("{}", call_twice(move || name));
}
