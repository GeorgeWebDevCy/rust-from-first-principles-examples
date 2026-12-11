// A helper attribute's options are checked by the macro, which can point at the
// one it doesn't know.
use ch25_describe::Describe;

#[derive(Describe)]
struct Ship {
    name: String,
    #[describe(hide)]
    owner: String,
}

fn main() {}
