trait Shape {
    fn area(&self) -> f64;
}

fn twice<S: Shape>(shape: &S) -> S {
    shape.clone()
}

fn main() {}
