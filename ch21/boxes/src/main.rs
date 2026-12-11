//! `Box`: one owner, on the heap. Recursive types and trait objects.
use std::f64::consts::PI;
use std::mem::size_of;

/// An arithmetic expression. A variant can't contain an `Expr` directly, which would
/// make the type infinitely large, but it can contain a `Box<Expr>`: a pointer.
#[derive(Debug)]
enum Expr {
    Number(f64),
    Add(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    Negate(Box<Expr>),
}

impl Expr {
    fn evaluate(&self) -> f64 {
        match self {
            Expr::Number(n) => *n,
            Expr::Add(a, b) => a.evaluate() + b.evaluate(),
            Expr::Multiply(a, b) => a.evaluate() * b.evaluate(),
            Expr::Negate(e) => -e.evaluate(),
        }
    }
}

fn number(n: f64) -> Box<Expr> {
    Box::new(Expr::Number(n))
}

fn main() {
    // A Box owns one value on the heap; the Box itself is one pointer.
    let boxed: Box<[u8; 1024]> = Box::new([7; 1024]);
    println!(
        "size_of::<Box<[u8; 1024]>>() = {}",
        size_of::<Box<[u8; 1024]>>()
    );
    println!("first byte: {}, through Deref", boxed[0]);

    // (2 + 3) * -4
    let expr = Expr::Multiply(
        Box::new(Expr::Add(number(2.0), number(3.0))),
        Box::new(Expr::Negate(number(4.0))),
    );
    println!("value: {}", expr.evaluate());
    println!("size_of::<Expr>() = {}", size_of::<Expr>());

    // Moving the value out of a Box: `*` takes ownership.
    let inner: Expr = *number(1.5);
    println!("unboxed: {inner:?}");

    // Box<dyn Trait>: values of different types behind one pointer type.
    let shapes: Vec<Box<dyn Fn(f64) -> f64>> =
        vec![Box::new(|r| PI * r * r), Box::new(|side| side * side)];
    for area in &shapes {
        println!("area of size 2: {:.2}", area(2.0));
    }
    println!(
        "size_of::<Box<dyn Fn(f64) -> f64>>() = {}",
        size_of::<Box<dyn Fn(f64) -> f64>>()
    );
}
