#[derive(Debug)]
enum ConfigError {
    MissingEquals,
}

fn parse_retries(line: &str) -> Result<u32, ConfigError> {
    let (_, value) = line.split_once('=').ok_or(ConfigError::MissingEquals)?;
    let retries = value.trim().parse::<u32>()?;
    Ok(retries)
}

fn main() {
    println!("{:?}", parse_retries("retries = 3"));
}
