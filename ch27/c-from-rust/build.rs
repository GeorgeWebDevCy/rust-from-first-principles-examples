//! Compiles the C library before the Rust code, and links it in.
fn main() {
    cc::Build::new().file("c/tides.c").compile("tides");
    println!("cargo::rerun-if-changed=c/tides.c");
    println!("cargo::rerun-if-changed=c/tides.h");
}
