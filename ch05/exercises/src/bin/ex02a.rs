fn main() {
    let title = String::from("Lumen");
    let heading = title.clone();
    let banner = format!("== {title} ==");
    println!("{heading}\n{banner}");
}
