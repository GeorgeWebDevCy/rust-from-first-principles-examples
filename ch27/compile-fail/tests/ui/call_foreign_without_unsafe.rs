// A foreign function not marked `safe fn` can only be called inside `unsafe`.
use std::ffi::{c_char, c_int};

unsafe extern "C" {
    fn atoi(text: *const c_char) -> c_int;
}

fn main() {
    println!("{}", atoi(c"42".as_ptr()));
}
