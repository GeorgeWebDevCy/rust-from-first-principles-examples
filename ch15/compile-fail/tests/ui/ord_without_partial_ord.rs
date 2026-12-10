// `Ord` requires `PartialOrd` (and `Eq`) to be implemented as well.
#[derive(PartialEq, Eq)]
struct Score(u32);

impl Ord for Score {
    fn cmp(&self, other: &Score) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}

fn main() {
    let _best = Score(3);
}
