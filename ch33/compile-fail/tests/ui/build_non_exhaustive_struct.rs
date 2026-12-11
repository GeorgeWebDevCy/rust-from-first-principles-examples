// `Version` is `#[non_exhaustive]`: another crate can read its fields, but
// can't build one from them, because a later release may add a field.
use ch33_api::Version;

fn main() {
    let version = Version {
        major: 1,
        minor: 0,
        patch: 0,
    };
    println!("{version}");
}
