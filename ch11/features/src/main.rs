fn main() {
    println!("{}", ch11_features::greet("Lumen"));

    #[cfg(feature = "loud")]
    println!("{}", ch11_features::shout("the loud feature is on"));

    #[cfg(not(feature = "loud"))]
    println!("the loud feature is off");
}
