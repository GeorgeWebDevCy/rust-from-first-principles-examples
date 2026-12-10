fn main() {
    let mut v = vec![1, 2, 3];
    let a = &mut v;
    a.push(4);
    let b = &v;
    println!("{b:?}");
}
