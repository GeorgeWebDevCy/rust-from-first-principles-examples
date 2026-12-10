//! Temperatures.

mod scale;

pub use scale::Scale;

/// A temperature in degrees Celsius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Celsius(pub f64);

impl Celsius {
    /// Converts to another scale.
    ///
    /// ```
    /// use ch11_files::Celsius;
    /// use ch11_files::temperature::Scale;
    ///
    /// assert_eq!(Celsius(100.0).to(Scale::Fahrenheit), 212.0);
    /// assert_eq!(Celsius(0.0).to(Scale::Kelvin), 273.15);
    /// ```
    pub fn to(self, scale: Scale) -> f64 {
        scale::from_celsius(self.0, scale)
    }
}
