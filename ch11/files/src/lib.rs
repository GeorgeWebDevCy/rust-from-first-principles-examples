//! Unit conversions, split across several files.
//!
//! ```
//! use ch11_files::length::Metres;
//!
//! let run = Metres(5000.0);
//! assert_eq!(run.to_kilometres(), 5.0);
//! ```

pub mod length;
pub mod temperature;

pub use temperature::Celsius;
