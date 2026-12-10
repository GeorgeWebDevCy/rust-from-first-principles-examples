//! Traits as interfaces: one trait, several types, and functions that accept any of them.
use std::fmt::Debug;

/// Something with an area and a perimeter.
trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;

    /// A default method: types get it for free, and may replace it.
    fn name(&self) -> String {
        String::from("shape")
    }

    /// A default method built on the required ones.
    fn describe(&self) -> String {
        format!("{} with area {:.2}", self.name(), self.area())
    }
}

#[derive(Debug)]
struct Circle {
    radius: f64,
}

#[derive(Debug)]
struct Rectangle {
    width: f64,
    height: f64,
}

/// A unit struct: no data, but it can still implement a trait.
#[derive(Debug)]
struct UnitSquare;

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }

    fn perimeter(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.radius
    }

    fn name(&self) -> String {
        format!("circle of radius {}", self.radius)
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }
}

impl Shape for UnitSquare {
    fn area(&self) -> f64 {
        1.0
    }

    fn perimeter(&self) -> f64 {
        4.0
    }

    fn name(&self) -> String {
        String::from("unit square")
    }
}

/// Works for any type that implements `Shape`.
fn report<S: Shape>(shape: &S) {
    println!("{} (perimeter {:.2})", shape.describe(), shape.perimeter());
}

/// `impl Trait` in argument position: each `impl Shape` is a separate, unnamed
/// type parameter, so `a` and `b` may be different kinds of shape.
fn is_larger(a: &impl Shape, b: &impl Shape) -> bool {
    a.area() > b.area()
}

/// Two bounds: the shape must also be printable with `{:?}`.
fn debug_report<S: Shape + Debug>(shape: &S) {
    println!("{shape:?} has area {:.2}", shape.area());
}

/// A `where` clause says the same thing when the bounds get long.
fn total_area<S>(shapes: &[S]) -> f64
where
    S: Shape,
{
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}

fn main() {
    let circle = Circle { radius: 1.5 };
    let rectangle = Rectangle {
        width: 3.0,
        height: 2.0,
    };

    report(&circle);
    report(&rectangle);
    report(&UnitSquare);

    println!(
        "circle larger than rectangle? {}",
        is_larger(&circle, &rectangle)
    );
    debug_report(&rectangle);

    let tiles = [
        Rectangle {
            width: 1.0,
            height: 2.0,
        },
        Rectangle {
            width: 0.5,
            height: 4.0,
        },
    ];
    println!("tiles cover {:.1}", total_area(&tiles));

    // Calling a trait method with the trait's name, as a plain function.
    println!("area via Shape::area: {:.2}", Shape::area(&circle));
}
