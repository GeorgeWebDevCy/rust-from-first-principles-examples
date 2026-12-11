//! Output formats: how a search's results are written out, chosen by name at run time.
use std::io::{self, Write};

use crate::folders::Folders;
use crate::record::{Record, write_csv, write_tsv};

/// One matching document, as an output format sees it. Its fields are the columns of
/// the csv and tsv formats.
#[derive(Debug, Clone, PartialEq, Record)]
pub struct Hit<'a> {
    pub path: &'a str,
    pub title: &'a str,
    pub score: f64,
}

/// Everything about a finished search that an output format may show.
#[derive(Debug, Clone, PartialEq)]
pub struct Report<'a> {
    /// The query, written out in full.
    pub query: String,
    /// The name of the scorer that ranked the hits.
    pub ranking: &'a str,
    /// The matching documents, best first.
    pub hits: Vec<Hit<'a>>,
    /// How many documents were searched.
    pub searched: usize,
}

/// A way of writing out a report. Implement it to add a format of your own.
pub trait OutputFormat {
    /// The name users choose the format by.
    fn name(&self) -> &str;

    /// Writes `report` to `out`, which may be standard output, a file or a buffer.
    fn write(&self, report: &Report, out: &mut dyn Write) -> io::Result<()>;
}

/// The format Lumen has always printed: one line per document, with a header and a
/// count.
pub struct Text;

/// One JSON object, for other programs to read.
pub struct Json;

/// Comma-separated values with a header row, for spreadsheets.
pub struct Csv;

/// Tab-separated values with a header row, for tools such as `cut` and `awk`.
pub struct Tsv;

/// Only the paths, one per line, for shell pipelines.
pub struct Paths;

impl OutputFormat for Text {
    fn name(&self) -> &str {
        "text"
    }

    fn write(&self, report: &Report, out: &mut dyn Write) -> io::Result<()> {
        writeln!(
            out,
            "query: {} (ranked by {})",
            report.query, report.ranking
        )?;
        for hit in &report.hits {
            writeln!(out, "  {:6.2}  {}: {}", hit.score, hit.path, hit.title)?;
        }
        writeln!(
            out,
            "{} of {} documents match",
            report.hits.len(),
            report.searched
        )
    }
}

impl OutputFormat for Json {
    fn name(&self) -> &str {
        "json"
    }

    fn write(&self, report: &Report, out: &mut dyn Write) -> io::Result<()> {
        write!(
            out,
            "{{\"query\":{},\"ranking\":{},\"searched\":{},\"hits\":[",
            json_string(&report.query),
            json_string(report.ranking),
            report.searched
        )?;
        for (i, hit) in report.hits.iter().enumerate() {
            if i > 0 {
                write!(out, ",")?;
            }
            write!(
                out,
                "{{\"path\":{},\"title\":{},\"score\":{}}}",
                json_string(hit.path),
                json_string(hit.title),
                hit.score
            )?;
        }
        writeln!(out, "]}}")
    }
}

impl OutputFormat for Csv {
    fn name(&self) -> &str {
        "csv"
    }

    fn write(&self, report: &Report, out: &mut dyn Write) -> io::Result<()> {
        write_csv(&report.hits, out)
    }
}

impl OutputFormat for Tsv {
    fn name(&self) -> &str {
        "tsv"
    }

    fn write(&self, report: &Report, out: &mut dyn Write) -> io::Result<()> {
        write_tsv(&report.hits, out)
    }
}

impl OutputFormat for Paths {
    fn name(&self) -> &str {
        "paths"
    }

    fn write(&self, report: &Report, out: &mut dyn Write) -> io::Result<()> {
        for hit in &report.hits {
            writeln!(out, "{}", hit.path)?;
        }
        Ok(())
    }
}

/// A JSON string literal: quoted, with quotes, backslashes and control characters
/// escaped.
fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A registry of output formats, looked up by name.
pub struct Formats {
    formats: Vec<Box<dyn OutputFormat>>,
}

impl Default for Formats {
    /// The built-in formats: text, json, csv, tsv, paths and folders.
    fn default() -> Self {
        Formats {
            formats: vec![
                Box::new(Text),
                Box::new(Json),
                Box::new(Csv),
                Box::new(Tsv),
                Box::new(Paths),
                Box::new(Folders),
            ],
        }
    }
}

impl Formats {
    /// Adds a format, replacing any format with the same name.
    pub fn register(&mut self, format: Box<dyn OutputFormat>) {
        let mut i = 0;
        while i < self.formats.len() {
            if self.formats[i].name() == format.name() {
                self.formats.remove(i);
            } else {
                i += 1;
            }
        }
        self.formats.push(format);
    }

    /// The format called `name`, if there is one.
    pub fn find(&self, name: &str) -> Option<&dyn OutputFormat> {
        for format in &self.formats {
            if format.name() == name {
                return Some(format.as_ref());
            }
        }
        None
    }

    /// The names of all the formats, in the order they were registered.
    pub fn names(&self) -> Vec<&str> {
        let mut names = Vec::new();
        for format in &self.formats {
            names.push(format.name());
        }
        names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report() -> Report<'static> {
        Report {
            query: String::from("(fog AND ships)"),
            ranking: "count",
            hits: vec![
                Hit {
                    path: "a.txt",
                    title: "Fog, \"thick\" fog",
                    score: 2.0,
                },
                Hit {
                    path: "b.txt",
                    title: "Ships",
                    score: 1.5,
                },
            ],
            searched: 3,
        }
    }

    fn render(format: &dyn OutputFormat) -> String {
        let mut buffer = Vec::new();
        format.write(&report(), &mut buffer).unwrap();
        String::from_utf8(buffer).unwrap()
    }

    #[test]
    fn text_is_lumens_usual_output() {
        assert_eq!(
            render(&Text),
            "query: (fog AND ships) (ranked by count)\n    2.00  a.txt: Fog, \"thick\" fog\n    1.50  b.txt: Ships\n2 of 3 documents match\n"
        );
    }

    #[test]
    fn json_escapes_quotes() {
        assert_eq!(
            render(&Json),
            "{\"query\":\"(fog AND ships)\",\"ranking\":\"count\",\"searched\":3,\"hits\":[{\"path\":\"a.txt\",\"title\":\"Fog, \\\"thick\\\" fog\",\"score\":2},{\"path\":\"b.txt\",\"title\":\"Ships\",\"score\":1.5}]}\n"
        );
        assert_eq!(json_string("a\\b\nc\u{1}"), "\"a\\\\b\\nc\\u0001\"");
    }

    #[test]
    fn csv_quotes_fields_that_need_it() {
        assert_eq!(
            render(&Csv),
            "path,title,score\na.txt,\"Fog, \"\"thick\"\" fog\",2\nb.txt,Ships,1.5\n"
        );
    }

    #[test]
    fn tsv_has_a_column_per_field() {
        assert_eq!(
            render(&Tsv),
            "path\ttitle\tscore\na.txt\tFog, \"thick\" fog\t2\nb.txt\tShips\t1.5\n"
        );
    }

    #[test]
    fn paths_are_one_per_line() {
        assert_eq!(render(&Paths), "a.txt\nb.txt\n");
    }

    struct Loud;

    impl OutputFormat for Loud {
        fn name(&self) -> &str {
            "text"
        }

        fn write(&self, report: &Report, out: &mut dyn Write) -> io::Result<()> {
            writeln!(out, "{} HITS", report.hits.len())
        }
    }

    #[test]
    fn the_registry_finds_and_replaces_formats_by_name() {
        let mut formats = Formats::default();
        assert_eq!(
            formats.names(),
            ["text", "json", "csv", "tsv", "paths", "folders"]
        );
        assert!(formats.find("xml").is_none());
        formats.register(Box::new(Loud));
        assert_eq!(
            formats.names(),
            ["json", "csv", "tsv", "paths", "folders", "text"]
        );
        assert_eq!(render(formats.find("text").unwrap()), "2 HITS\n");
    }
}
