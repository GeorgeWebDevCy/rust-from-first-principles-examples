// Since the 2024 edition, an `extern` block must be marked `unsafe`: Rust can't check
// that its declarations match the foreign code.
use std::ffi::c_int;

extern "C" {
    fn abs(x: c_int) -> c_int;
}

fn main() {
    println!("{}", unsafe { abs(-3) });
}
