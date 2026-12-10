trait Shape {
    fn area(&self) -> f64;
}

struct Scene {
    shapes: Vec<dyn Shape>,
}

fn main() {}
