//! A library with an optional feature, `loud`.

/// Greets someone: quietly by default, loudly with the `loud` feature.
pub fn greet(name: &str) -> String {
    let greeting = format!("hello, {name}");
    if cfg!(feature = "loud") {
        greeting.to_uppercase() + "!"
    } else {
        greeting
    }
}

/// Only exists when the `loud` feature is enabled.
#[cfg(feature = "loud")]
pub fn shout(text: &str) -> String {
    text.to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(not(feature = "loud"))]
    fn quiet_by_default() {
        assert_eq!(greet("Lumen"), "hello, Lumen");
    }

    #[test]
    #[cfg(feature = "loud")]
    fn loud_with_the_feature() {
        assert_eq!(greet("Lumen"), "HELLO, LUMEN!");
        assert_eq!(shout("fog"), "FOG");
    }
}
