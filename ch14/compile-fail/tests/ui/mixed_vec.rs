trait Shape {
    fn area(&self) -> f64;
}

struct Circle;
struct Square;

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        1.0
    }
}

fn main() {
    let shapes = vec![Box::new(Circle), Box::new(Square)];
    println!("{}", shapes.len());
}
