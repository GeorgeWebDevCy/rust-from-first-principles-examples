//! Compiles the C part of this program, against the header the Rust library provides.
fn main() {
    cc::Build::new()
        .file("c/host.c")
        .include("../export/include")
        .compile("host");
    println!("cargo::rerun-if-changed=c/host.c");
    println!("cargo::rerun-if-changed=../export/include/tally.h");
}
