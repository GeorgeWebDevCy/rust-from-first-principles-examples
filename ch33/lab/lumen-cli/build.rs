//! Tells the program what it was built for, so `lumen --version` can say. A
//! build script runs before the crate is compiled; Cargo gives it the target
//! and the enabled features in environment variables, and `cargo:` lines on
//! its standard output pass values on to the compiler.
fn main() {
    let target = std::env::var("TARGET").expect("Cargo sets TARGET for build scripts");
    let embedders = if std::env::var_os("CARGO_FEATURE_MINILM").is_some() {
        "hashing, minilm"
    } else {
        "hashing"
    };
    println!("cargo::rustc-env=LUMEN_TARGET={target}");
    println!("cargo::rustc-env=LUMEN_EMBEDDERS={embedders}");
}
