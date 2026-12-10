//! The same computation through static and dynamic dispatch.

pub trait Shape {
    fn area(&self) -> f64;
}

pub struct Circle {
    pub radius: f64,
}

pub struct Square {
    pub side: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.radius * self.radius
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

/// Static dispatch: one copy per type, and `area` can be inlined.
pub fn total_static<S: Shape>(shapes: &[S]) -> f64 {
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}

/// Dynamic dispatch: one copy, and each `area` call goes through the vtable.
pub fn total_dynamic(shapes: &[Box<dyn Shape>]) -> f64 {
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}

/// `n` circles of radius 0, 1, 2, ..., as values and as boxed trait objects.
pub fn circles(n: u32) -> (Vec<Circle>, Vec<Box<dyn Shape>>) {
    let mut plain = Vec::new();
    let mut boxed: Vec<Box<dyn Shape>> = Vec::new();
    for i in 0..n {
        let radius = f64::from(i % 10);
        plain.push(Circle { radius });
        boxed.push(Box::new(Circle { radius }));
    }
    (plain, boxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_give_the_same_total() {
        let (plain, boxed) = circles(4);
        assert_eq!(total_static(&plain), 42.0);
        assert_eq!(total_dynamic(&boxed), 42.0);
        assert_eq!(total_static(&[Square { side: 2.0 }]), 4.0);
    }
}
