struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn into_square(self) -> Rectangle {
        let side = self.width.max(self.height);
        Rectangle {
            width: side,
            height: side,
        }
    }
}

fn main() {
    let window = Rectangle {
        width: 30,
        height: 50,
    };
    let square = window.into_square();
    println!("{} {}", square.area(), window.area());
}
