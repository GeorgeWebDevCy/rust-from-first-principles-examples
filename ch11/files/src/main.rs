use ch11_files::Celsius;
use ch11_files::length::Metres;
use ch11_files::temperature::Scale;

fn main() {
    let climb = Metres(8848.86);
    println!(
        "{:?} is {:.2} km or {:.0} ft",
        climb,
        climb.to_kilometres(),
        climb.to_feet()
    );

    let day = Celsius(21.5);
    for scale in [Scale::Celsius, Scale::Fahrenheit, Scale::Kelvin] {
        println!("{:?}: {:.2}", scale, day.to(scale));
    }
}
