fn main() {
    let mut v = vec![1, 2, 3];
    let a = &v;
    let b = &v;
    println!("{a:?} {b:?}");
    v.push(4);
}
