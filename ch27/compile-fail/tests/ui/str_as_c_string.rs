// A `&str` isn't a C string: it has no NUL at the end, and its type isn't a pointer.
use std::ffi::{c_char, c_int};

unsafe extern "C" {
    fn atoi(text: *const c_char) -> c_int;
}

fn main() {
    println!("{}", unsafe { atoi("42") });
}
