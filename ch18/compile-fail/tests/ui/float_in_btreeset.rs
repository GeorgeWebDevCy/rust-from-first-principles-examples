// A `BTreeSet` keeps its items in order, so they must be `Ord`; `f64` isn't.
use std::collections::BTreeSet;

fn main() {
    let mut readings = BTreeSet::new();
    readings.insert(2.5_f64);
}
