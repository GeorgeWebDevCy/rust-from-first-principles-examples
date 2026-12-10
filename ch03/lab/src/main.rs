//! Lab 3: show how a whole number is stored as each integer type and as an f64.
use std::env;
use std::process;

fn main() {
    let arg = match env::args().nth(1) {
        Some(arg) => arg,
        None => {
            eprintln!("usage: inspect <whole number>");
            process::exit(2);
        }
    };
    let n: i64 = match arg.parse() {
        Ok(n) => n,
        Err(error) => {
            eprintln!("inspect: {arg:?} is not a whole number: {error}");
            process::exit(1);
        }
    };

    println!("{n} as each integer type (bytes in little-endian order):");
    row("i8", i8::try_from(n).ok().map(|v| v.to_le_bytes().to_vec()));
    row("u8", u8::try_from(n).ok().map(|v| v.to_le_bytes().to_vec()));
    row(
        "i16",
        i16::try_from(n).ok().map(|v| v.to_le_bytes().to_vec()),
    );
    row(
        "u16",
        u16::try_from(n).ok().map(|v| v.to_le_bytes().to_vec()),
    );
    row(
        "i32",
        i32::try_from(n).ok().map(|v| v.to_le_bytes().to_vec()),
    );
    row(
        "u32",
        u32::try_from(n).ok().map(|v| v.to_le_bytes().to_vec()),
    );
    row("i64", Some(n.to_le_bytes().to_vec()));
    row(
        "u64",
        u64::try_from(n).ok().map(|v| v.to_le_bytes().to_vec()),
    );

    let bits = (n as f64).to_bits();
    let sign = bits >> 63;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & ((1 << 52) - 1);
    println!("{n} as f64:");
    println!("  sign {sign}, exponent {exponent:011b}, fraction {fraction:052b}");
}

fn row(name: &str, bytes: Option<Vec<u8>>) {
    match bytes {
        Some(bytes) => println!("  {name:<4} {}", hex(&bytes)),
        None => println!("  {name:<4} does not fit"),
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::new();
    for byte in bytes {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_separates_bytes_with_spaces() {
        assert_eq!(hex(&[0x2c, 0x01]), "2c 01");
        assert_eq!(hex(&[0xff]), "ff");
        assert_eq!(hex(&[]), "");
    }
}
