// The derive reports its own error, pointing at the enum's name.
use ch25_describe::Describe;

#[derive(Describe)]
enum Tide {
    Rising,
    Falling,
}

fn main() {}
