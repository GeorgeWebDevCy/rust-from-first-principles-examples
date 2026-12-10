#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    fn turn_right(self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }
}

#[derive(Debug)]
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle(f64, f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
            Shape::Triangle(a, b, c) => {
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Level {
    Low = 1,
    Medium = 5,
    High = 10,
}

fn main() {
    let mut facing = Direction::North;
    for _ in 0..3 {
        facing = facing.turn_right();
    }
    println!("after three right turns: {facing:?}");
    println!("back to north? {}", facing.turn_right() == Direction::North);

    let shapes = [
        Shape::Circle { radius: 1.0 },
        Shape::Rectangle {
            width: 3.0,
            height: 4.0,
        },
        Shape::Triangle(3.0, 4.0, 5.0),
    ];
    for shape in &shapes {
        println!("{shape:?} has area {:.2}", shape.area());
    }

    for level in [Level::Low, Level::Medium, Level::High] {
        println!("{level:?} = {}", level as u8);
    }
    println!(
        "an enum of three shapes takes {} bytes",
        std::mem::size_of::<Shape>()
    );
}
