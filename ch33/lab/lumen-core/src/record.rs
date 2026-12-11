//! Records: structs whose fields are the columns of a table. Derive [`Record`] for a
//! struct, and [`write_csv`] and [`write_tsv`] can write a list of them.
use std::io::{self, Write};

/// Derives [`Record`](trait@Record) from a struct's named fields. Each field is a column,
/// named after the field unless it has `#[record(rename = "...")]`, and left out if
/// it has `#[record(skip)]`. Every column's type must implement `Display`.
pub use lumen_derive::Record;

/// A struct whose fields can be written as a row of a table.
pub trait Record {
    /// The column headings, in order.
    const COLUMNS: &'static [&'static str];

    /// This row's values, one for each column, in the same order.
    fn values(&self) -> Vec<String>;
}

/// Writes `rows` as comma-separated values, with a header row.
pub fn write_csv<R: Record>(rows: &[R], out: &mut dyn Write) -> io::Result<()> {
    write_row(R::COLUMNS.iter().map(|c| csv_field(c)), ",", out)?;
    for row in rows {
        write_row(row.values().iter().map(|v| csv_field(v)), ",", out)?;
    }
    Ok(())
}

/// Writes `rows` as tab-separated values, with a header row. Tabs and line breaks
/// inside values become spaces, since TSV has no way to quote them.
pub fn write_tsv<R: Record>(rows: &[R], out: &mut dyn Write) -> io::Result<()> {
    write_row(R::COLUMNS.iter().map(|c| tsv_field(c)), "\t", out)?;
    for row in rows {
        write_row(row.values().iter().map(|v| tsv_field(v)), "\t", out)?;
    }
    Ok(())
}

fn write_row(
    fields: impl Iterator<Item = String>,
    separator: &str,
    out: &mut dyn Write,
) -> io::Result<()> {
    let line: Vec<String> = fields.collect();
    writeln!(out, "{}", line.join(separator))
}

/// A CSV field, quoted if it contains a comma, a quote or a line break.
fn csv_field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

fn tsv_field(text: &str) -> String {
    text.replace(['\t', '\n', '\r'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Record)]
    struct Tide {
        place: &'static str,
        #[record(rename = "height (m)")]
        height: f64,
        #[record(skip)]
        #[allow(dead_code)]
        note: Vec<u8>,
    }

    fn tides() -> Vec<Tide> {
        vec![
            Tide {
                place: "Harbour, east",
                height: 4.5,
                note: Vec::new(),
            },
            Tide {
                place: "Point\tnorth",
                height: 3.0,
                note: Vec::new(),
            },
        ]
    }

    #[test]
    fn columns_follow_the_fields_and_options() {
        assert_eq!(Tide::COLUMNS, ["place", "height (m)"]);
        assert_eq!(tides()[0].values(), ["Harbour, east", "4.5"]);
    }

    #[test]
    fn csv_quotes_where_needed() {
        let mut out = Vec::new();
        write_csv(&tides(), &mut out).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "place,height (m)\n\"Harbour, east\",4.5\nPoint\tnorth,3\n"
        );
    }

    #[test]
    fn tsv_replaces_tabs() {
        let mut out = Vec::new();
        write_tsv(&tides(), &mut out).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "place\theight (m)\nHarbour, east\t4.5\nPoint north\t3\n"
        );
    }
}
