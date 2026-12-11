//! A program whose C part calls a Rust library through its C interface. Rust starts
//! it, but the calls from `host.c` go through `tally.h`, exactly as from any C program.
use std::ffi::c_int;

// Linking the library in: nothing here uses it from Rust, but the C code does.
use ch27_export as _;

unsafe extern "C" {
    safe fn run_host() -> c_int;
}

fn main() {
    println!("Rust: calling the C code");
    let added = run_host();
    println!("Rust: the C code added {added} words");
}
