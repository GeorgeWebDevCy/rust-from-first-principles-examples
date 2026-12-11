//! Compiles Exercise 3's C function.
fn main() {
    cc::Build::new().file("c/stats.c").compile("stats");
    println!("cargo::rerun-if-changed=c/stats.c");
}
