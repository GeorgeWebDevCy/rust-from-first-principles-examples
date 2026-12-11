// Reading a union's field needs `unsafe`: the compiler can't know which field holds a
// value.
union Bits {
    float: f32,
    int: u32,
}

fn main() {
    let bits = Bits { float: 1.0 };
    println!("{}", bits.int);
}
