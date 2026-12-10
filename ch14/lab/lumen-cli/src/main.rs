//! `lumen`: search plain-text files with AND, OR and NOT, and rank the results.
use std::error::Error;
use std::io::{self, Write};
use std::process;

use clap::{Parser, ValueEnum};
use lumen_core::{
    Count, Formats, Hit, Index, LumenError, OutputFormat, Query, Report, Scorer, Stemming, TfIdf,
    Tokenizer, index_files, index_files_with,
};

/// Search plain-text files with AND, OR and NOT.
#[derive(Parser)]
#[command(name = "lumen", version)]
struct Args {
    /// The query, such as "fog AND NOT (ships OR gulls)"
    query: String,
    /// The files to search
    #[arg(required = true)]
    files: Vec<String>,
    /// How to rank the matching documents
    #[arg(long, value_enum, default_value_t = Ranking::Count)]
    rank: Ranking,
    /// Treat simple plurals as the same word ("ships" finds "ship")
    #[arg(long)]
    stem: bool,
    /// How to print the results: text, json, csv, paths or markdown
    #[arg(long, default_value = "text")]
    format: String,
}

/// The scorers a user can choose on the command line.
#[derive(Clone, Copy, ValueEnum)]
enum Ranking {
    /// Most occurrences first
    Count,
    /// Rarer and denser words count for more
    Tfidf,
}

/// A format the library doesn't know about, added by this program.
struct Markdown;

impl OutputFormat for Markdown {
    fn name(&self) -> &str {
        "markdown"
    }

    fn write(&self, report: &Report, out: &mut dyn Write) -> io::Result<()> {
        writeln!(out, "| Score | Document | Title |")?;
        writeln!(out, "|---:|---|---|")?;
        for hit in &report.hits {
            let title = hit.title.replace('|', "\\|");
            writeln!(out, "| {:.2} | `{}` | {title} |", hit.score, hit.path)?;
        }
        Ok(())
    }
}

fn run(args: &Args) -> Result<(), LumenError> {
    let query = Query::parse(&args.query)?;

    let mut formats = Formats::default();
    formats.register(Box::new(Markdown));
    let Some(format) = formats.find(&args.format) else {
        return Err(LumenError::UnknownFormat {
            name: args.format.clone(),
            known: formats.names().join(", "),
        });
    };

    // A scorer chosen at run time: one variable, whichever type it is.
    let scorer: Box<dyn Scorer> = match args.rank {
        Ranking::Count => Box::new(Count),
        Ranking::Tfidf => Box::new(TfIdf),
    };

    // The tokenizer stays a generic parameter of the index, so it still needs a branch.
    if args.stem {
        let index = index_files_with(&args.files, Stemming)?;
        print(&query, &index, scorer.as_ref(), format)
    } else {
        print(&query, &index_files(&args.files)?, scorer.as_ref(), format)
    }
}

fn print<T: Tokenizer>(
    query: &Query,
    index: &Index<T>,
    scorer: &dyn Scorer,
    format: &dyn OutputFormat,
) -> Result<(), LumenError> {
    let mut hits = Vec::new();
    for (id, score) in query.ranked(index, scorer) {
        if let Some(document) = index.document(id) {
            hits.push(Hit {
                path: document.path(),
                title: document.title(),
                score,
            });
        }
    }
    let report = Report {
        query: query.to_text(),
        ranking: scorer.name(),
        hits,
        searched: index.len(),
    };
    let mut out = io::stdout().lock();
    format.write(&report, &mut out).map_err(LumenError::Write)
}

/// The error and each of its causes, joined with ": ".
fn report(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut current = error.source();
    while let Some(cause) = current {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        current = cause.source();
    }
    text
}

fn main() {
    let args = Args::parse();
    if let Err(error) = run(&args) {
        eprintln!("lumen: {}", report(&error));
        process::exit(error.exit_code());
    }
}
