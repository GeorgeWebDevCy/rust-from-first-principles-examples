// A function-like macro can check its input while compiling.
use ch25_describe::hex;

fn main() {
    let bytes = hex!("ff 0g");
    println!("{bytes:?}");
}
