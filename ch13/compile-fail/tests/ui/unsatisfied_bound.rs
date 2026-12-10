trait Shape {
    fn area(&self) -> f64;
}

fn report<S: Shape>(shape: &S) {
    println!("area {}", shape.area());
}

struct Label {
    text: String,
}

fn main() {
    report(&Label {
        text: String::from("not a shape"),
    });
}
