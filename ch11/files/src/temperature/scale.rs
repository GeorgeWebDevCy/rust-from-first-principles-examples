//! Temperature scales. This module is private to `temperature`; only `Scale` is
//! re-exported.

/// A temperature scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scale {
    Celsius,
    Fahrenheit,
    Kelvin,
}

pub(super) fn from_celsius(degrees: f64, scale: Scale) -> f64 {
    match scale {
        Scale::Celsius => degrees,
        Scale::Fahrenheit => degrees * 9.0 / 5.0 + 32.0,
        Scale::Kelvin => degrees + 273.15,
    }
}
