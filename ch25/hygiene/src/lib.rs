//! A library that exports a macro. Exported macros live at the crate's root, whatever
//! module defines them, and use `$crate` to name the crate's own items.

/// Counts how many checks have passed and failed.
#[derive(Debug, Default)]
pub struct Tally {
    pub passed: u32,
    pub failed: u32,
}

impl Tally {
    /// Records one result, printing failures with where they came from.
    pub fn record(&mut self, ok: bool, what: &str, line: u32) {
        if ok {
            self.passed += 1;
        } else {
            self.failed += 1;
            println!("  line {line}: failed: {what}");
        }
    }
}

/// `check!(tally, condition)` records whether `condition` holds, along with its
/// source text and line.
#[macro_export]
macro_rules! check {
    ($tally:expr, $condition:expr) => {
        $crate::Tally::record(&mut $tally, $condition, stringify!($condition), line!())
    };
}
