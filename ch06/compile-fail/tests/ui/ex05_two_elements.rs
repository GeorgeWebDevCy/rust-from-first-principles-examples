fn main() {
    let mut values = [4, 9, 2];
    let first = &mut values[0];
    let largest = &mut values[1];
    std::mem::swap(first, largest);
    println!("{values:?}");
}
