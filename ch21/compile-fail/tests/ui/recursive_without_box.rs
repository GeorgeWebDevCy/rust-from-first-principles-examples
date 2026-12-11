// A type can't contain itself directly: it would have no finite size.
enum List {
    Empty,
    Item(i32, List),
}

fn main() {
    let _list = List::Item(1, List::Empty);
}
