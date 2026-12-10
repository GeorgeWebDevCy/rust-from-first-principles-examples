fn main() {
    let mut v = vec![1, 2, 3];
    let a = &mut v;
    let b = &v;
    a.push(4);
    println!("{b:?}");
}
