//! Using the procedural macros from `ch25-describe`.
use ch25_describe::{Describe, hex, logged};

#[derive(Describe)]
struct Ship {
    name: String,
    tonnes: u32,
    #[describe(skip)]
    #[allow(dead_code)]
    owner_phone: String,
    ports: Vec<&'static str>,
}

#[derive(Describe)]
struct Pair<T: std::fmt::Debug> {
    left: T,
    right: T,
}

#[logged]
fn fuel_needed(distance: u32, per_km: u32) -> u32 {
    if distance == 0 {
        return 0;
    }
    distance * per_km + 100
}

#[logged]
fn parse_depth(text: &str) -> Result<u32, std::num::ParseIntError> {
    let metres = text.trim().parse::<u32>()?;
    Ok(metres)
}

const MAGIC: [u8; 4] = hex!("89 50 4e 47");

fn main() {
    let ship = Ship {
        name: String::from("Kittiwake"),
        tonnes: 1200,
        owner_phone: String::from("555 0100"),
        ports: vec!["Harbour", "Lighthouse Point"],
    };
    println!("{:?}", Ship::FIELDS);
    print!("{}", ship.describe());

    let pair = Pair {
        left: 'a',
        right: 'z',
    };
    println!("{:?}", Pair::<char>::FIELDS);
    print!("{}", pair.describe());

    fuel_needed(0, 30);
    fuel_needed(40, 30);
    parse_depth(" 12 ").ok();
    parse_depth("deep").ok();

    println!("{MAGIC:02x?}");
}
