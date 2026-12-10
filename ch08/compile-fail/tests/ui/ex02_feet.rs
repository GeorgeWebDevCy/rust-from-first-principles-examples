struct Metres(f64);
struct Feet(f64);

fn climb(height: Metres) -> String {
    format!("climbed {:.1} m", height.0)
}

fn main() {
    let height = Feet(1000.0);
    println!("{}", climb(height));
}
