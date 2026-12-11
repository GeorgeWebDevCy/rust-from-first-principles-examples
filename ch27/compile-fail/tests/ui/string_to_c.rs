// C has no idea what a Rust `String` is: the lint `improper_ctypes` catches it.
#![deny(improper_ctypes)]

unsafe extern "C" {
    fn puts(text: String) -> i32;
}

fn main() {
    unsafe { puts(String::from("fog")) };
}
