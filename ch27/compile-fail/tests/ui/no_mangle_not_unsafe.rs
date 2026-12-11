// `no_mangle` can clash with any other symbol of the same name in the program, so
// since the 2024 edition it's written `#[unsafe(no_mangle)]`.
#[no_mangle]
pub extern "C" fn tide_height() -> f64 {
    4.5
}

fn main() {}
