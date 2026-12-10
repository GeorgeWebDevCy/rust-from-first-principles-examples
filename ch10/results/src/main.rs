use std::num::ParseIntError;

fn parse_port(text: &str) -> Result<u16, ParseIntError> {
    text.trim().parse::<u16>()
}

fn parse_address(text: &str) -> Result<(String, u16), String> {
    let (host, port) = text.split_once(':').ok_or(format!("{text:?} has no ':'"))?;
    let port = parse_port(port).map_err(|error| format!("bad port {port:?}: {error}"))?;
    Ok((host.to_string(), port))
}

fn main() {
    for input in ["8080", " 443 ", "99999", "http", ""] {
        match parse_port(input) {
            Ok(port) => println!("{input:?}: port {port}"),
            Err(error) => println!("{input:?}: {error}"),
        }
    }

    println!("{:?}", parse_port("80").map(|port| port + 1));
    println!("{}", parse_port("x").unwrap_or(8080));
    println!("{:?} {:?}", parse_port("22").ok(), parse_port("x").ok());
    println!("{}", parse_port("22").is_ok());

    for input in ["localhost:8080", "localhost", "localhost:web"] {
        println!("{:?}", parse_address(input));
    }
}
