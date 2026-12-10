//! Lengths.

/// A length in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metres(pub f64);

impl Metres {
    /// Converts to kilometres.
    ///
    /// ```
    /// use ch11_files::length::Metres;
    /// assert_eq!(Metres(1500.0).to_kilometres(), 1.5);
    /// ```
    pub fn to_kilometres(self) -> f64 {
        self.0 / 1000.0
    }

    /// Converts to feet (one foot is exactly 0.3048 metres).
    pub fn to_feet(self) -> f64 {
        self.0 / 0.3048
    }
}
