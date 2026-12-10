#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    const MAX_SIDE: u32 = 10_000;

    fn new(width: u32, height: u32) -> Self {
        Self {
            width: width.min(Self::MAX_SIDE),
            height: height.min(Self::MAX_SIDE),
        }
    }

    fn square(side: u32) -> Self {
        Self::new(side, side)
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }

    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }

    fn into_square(self) -> Rectangle {
        let side = self.width.max(self.height);
        Rectangle::square(side)
    }
}

impl Rectangle {
    fn describe(&self) -> String {
        format!("{} x {} (area {})", self.width, self.height, self.area())
    }
}

fn main() {
    let mut window = Rectangle::new(30, 50);
    let pane = Rectangle::square(10);
    println!("{}", window.describe());
    println!("window holds pane? {}", window.can_hold(&pane));

    window.scale(2);
    println!("scaled: {}", window.describe());
    println!("same call, written out: {}", Rectangle::area(&window));

    let square = window.into_square();
    println!("{square:?}");
    println!("huge: {:?}", Rectangle::new(1_000_000, 3));
}
