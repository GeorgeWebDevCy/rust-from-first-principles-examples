//! Trait objects: values of different types, used through one trait.
use std::mem::size_of;

trait Shape {
    fn area(&self) -> f64;

    fn name(&self) -> String {
        String::from("shape")
    }
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }

    fn name(&self) -> String {
        format!("circle of radius {}", self.radius)
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn name(&self) -> String {
        format!("{} by {} rectangle", self.width, self.height)
    }
}

/// One function, compiled once, for every kind of shape.
fn describe(shape: &dyn Shape) -> String {
    format!("{} with area {:.2}", shape.name(), shape.area())
}

/// A slice of boxed trait objects can mix types.
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}

/// Chooses a type at run time, which generics can't do.
fn parse_shape(text: &str) -> Option<Box<dyn Shape>> {
    let mut words = text.split_whitespace();
    match words.next()? {
        "circle" => Some(Box::new(Circle {
            radius: number(words.next())?,
        })),
        "rectangle" => Some(Box::new(Rectangle {
            width: number(words.next())?,
            height: number(words.next())?,
        })),
        _ => None,
    }
}

fn number(word: Option<&str>) -> Option<f64> {
    word?.parse().ok()
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 1.0 }),
        Box::new(Rectangle {
            width: 3.0,
            height: 2.0,
        }),
        Box::new(Circle { radius: 0.5 }),
    ];
    for shape in &shapes {
        println!("{}", describe(shape.as_ref()));
    }
    println!("total area {:.2}", total_area(&shapes));

    // A plain reference to a concrete value converts to `&dyn Shape` too.
    let square = Rectangle {
        width: 2.0,
        height: 2.0,
    };
    println!("{}", describe(&square));

    for line in ["circle 2", "rectangle 4 0.5", "triangle 3", "circle wide"] {
        match parse_shape(line) {
            Some(shape) => println!("{line:?} -> {}", describe(shape.as_ref())),
            None => println!("{line:?} -> not a shape"),
        }
    }

    let word = size_of::<usize>();
    println!(
        "&Circle: {} words, &dyn Shape: {} words, Box<dyn Shape>: {} words",
        size_of::<&Circle>() / word,
        size_of::<&dyn Shape>() / word,
        size_of::<Box<dyn Shape>>() / word
    );
}
