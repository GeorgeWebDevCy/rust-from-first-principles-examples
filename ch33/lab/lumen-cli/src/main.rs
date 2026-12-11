//! `lumen`: search plain-text files with AND, OR and NOT, and rank the results.
use std::cmp::Reverse;
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::process;

use clap::{ArgGroup, Parser, ValueEnum};
use lumen_ask::{Check, Source, ask, retrieve};
use lumen_classify::{Classifier, cross_validate, labelled};
use lumen_core::arena::StrArena;
use lumen_core::parallel::default_jobs;
use lumen_core::pipeline::{min_words, path_contains, title_boost};
use lumen_core::vocab::common_words;
use lumen_core::{
    Count, DocId, Formats, Hit, Index, LumenError, OutputFormat, Pipeline, Query, Report, Scorer,
    Stemming, TfIdf, Tokenizer, Words, index_paths, store, topk::top_k,
};
use lumen_embed::{Embedder, HashingEmbedder, rank_by_meaning};
#[cfg(feature = "stats")]
use lumen_stats::PolarsError;
use regex::Regex;
use serde::Deserialize;

mod config;

use config::Config;

/// Search plain-text files with AND, OR and NOT.
#[derive(Parser)]
#[command(name = "lumen", version, long_version = LONG_VERSION)]
#[command(group(ArgGroup::new("embedding").args(["meaning", "answer"]).multiple(true)))]
struct Args {
    /// The query, such as "fog AND NOT (ships OR gulls)"
    query: String,
    /// The files to search, and folders whose .txt and .md files to search
    #[arg(required_unless_present = "index")]
    files: Vec<String>,
    /// Search an index saved with --save instead of reading files
    #[arg(long, value_name = "FILE", conflicts_with = "files")]
    index: Option<String>,
    /// Save the index to FILE, to search it later with --index
    #[arg(long, value_name = "FILE")]
    save: Option<String>,
    /// How to rank the matching documents
    #[arg(long, value_enum, default_value_t = Ranking::Count)]
    rank: Ranking,
    /// Treat simple plurals as the same word ("ships" finds "ship")
    #[arg(long)]
    stem: bool,
    /// How to print the results: text, json, csv, tsv, paths, folders or markdown
    #[arg(long, default_value = "text")]
    format: String,
    /// Rank the matches by how similar their words are to FILE's
    #[arg(long, value_name = "FILE", conflicts_with = "rank")]
    like: Option<String>,
    /// Only documents of at least N words
    #[arg(long, value_name = "N")]
    min_words: Option<usize>,
    /// Only documents of at most N words
    #[arg(long, value_name = "N")]
    max_words: Option<usize>,
    /// Only documents whose path contains TEXT
    #[arg(long = "in", value_name = "TEXT")]
    within: Option<String>,
    /// Only documents whose text matches the regular expression PATTERN
    #[arg(long, value_name = "PATTERN", value_parser = Regex::new)]
    matching: Option<Regex>,
    /// Multiply the score of documents whose title has a query word by FACTOR
    #[arg(long, value_name = "FACTOR", value_parser = positive)]
    boost_title: Option<f64>,
    /// Show at most N results
    #[arg(long, value_name = "N")]
    top: Option<usize>,
    /// Also show the N most common words in the matching documents
    #[arg(long, value_name = "N")]
    words: Option<usize>,
    /// Read and tokenize files on N threads [default: one per processor]
    #[arg(long, value_name = "N")]
    jobs: Option<NonZero<usize>>,
    /// Write a table of every document to FILE (.csv or .parquet), and show a
    /// summary of each folder and the most similar documents
    #[arg(long, value_name = "FILE")]
    stats: Option<String>,
    /// Train a classifier on FOLDER, whose subfolders are the labels, and label each
    /// match
    #[arg(long, value_name = "FOLDER")]
    classify: Option<String>,
    /// Label each match with a classifier saved by --save-classifier
    #[arg(long, value_name = "FILE", conflicts_with = "classify")]
    classifier: Option<String>,
    /// Save the classifier that --classify trains to FILE
    #[arg(long, value_name = "FILE", requires = "classify")]
    save_classifier: Option<String>,
    /// Rank the matches by how close their meaning is to TEXT
    #[arg(long, value_name = "TEXT", conflicts_with_all = ["rank", "like"])]
    meaning: Option<String>,
    /// The embedder that --meaning and --answer compare texts with [default: hashing]
    #[arg(long, value_enum, requires = "embedding")]
    embedder: Option<Embedding>,
    /// Answer QUESTION from the matches, citing them, with the language model
    /// that LLM_MODEL or lumen.toml names, instead of listing them
    #[arg(long, value_name = "QUESTION", conflicts_with_all = ["format", "meaning", "like", "words"])]
    answer: Option<String>,
    /// Read settings from FILE [default: LUMEN_CONFIG, or lumen.toml if it exists]
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,
}

/// What `lumen --version` shows: the version, and what this build can do, for
/// bug reports. The build script provides the target and the embedders.
const LONG_VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    "\ntarget: ",
    env!("LUMEN_TARGET"),
    "\nembedders: ",
    env!("LUMEN_EMBEDDERS"),
);

/// Parses a number greater than zero. Clap calls it through a function pointer.
fn positive(text: &str) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(value) if value.is_finite() && value > 0.0 => Ok(value),
        _ => Err(format!("{text:?} is not a number greater than 0")),
    }
}

/// The ranking pipeline the options ask for. Its stages may borrow `args`.
fn build_pipeline<'a>(args: &'a Args, query: &Query) -> Pipeline<'a> {
    let mut pipeline = Pipeline::new();
    if let Some(n) = args.min_words {
        pipeline = pipeline.keep("min-words", min_words(n));
    }
    if let Some(n) = args.max_words {
        // A closure written in place. `move` copies `n` into it.
        pipeline = pipeline.keep("max-words", move |document| document.word_count() <= n);
    }
    if let Some(text) = &args.within {
        pipeline = pipeline.keep("in", path_contains(text));
    }
    if let Some(pattern) = &args.matching {
        // The closure borrows the compiled pattern from `args`.
        pipeline = pipeline.keep("matching", |document| pattern.is_match(document.text()));
    }
    if let Some(factor) = args.boost_title {
        let mut terms = Vec::new();
        for term in query.terms() {
            terms.push(term.to_string());
        }
        pipeline = pipeline.adjust("boost-title", title_boost(terms, factor));
    }
    if let Some(n) = args.top {
        pipeline = pipeline.limit(n);
    }
    pipeline
}

/// The scorers a user can choose on the command line.
#[derive(Clone, Copy, ValueEnum)]
enum Ranking {
    /// Most occurrences first
    Count,
    /// Rarer and denser words count for more
    Tfidf,
}

/// The embedders a user can choose on the command line or in `lumen.toml`.
#[derive(Debug, Clone, Copy, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Embedding {
    /// Shared words and pieces of words; needs no model
    Hashing,
    /// The MiniLM sentence model (needs the minilm feature; downloads 90 MB once)
    Minilm,
}

/// Builds the embedder `--embedder` asks for.
fn embedder(choice: Embedding) -> Result<Box<dyn Embedder>, LumenError> {
    match choice {
        Embedding::Hashing => Ok(Box::new(HashingEmbedder::new(256))),
        #[cfg(feature = "minilm")]
        Embedding::Minilm => match lumen_embed::MiniLm::load() {
            Ok(model) => Ok(Box::new(model)),
            Err(source) => Err(LumenError::Embed {
                embedder: String::from("minilm"),
                source,
            }),
        },
        #[cfg(not(feature = "minilm"))]
        Embedding::Minilm => Err(LumenError::Embed {
            embedder: String::from("minilm"),
            source: "this lumen was built without the minilm feature".into(),
        }),
    }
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

    let like = match &args.like {
        Some(path) => Some(fs::read_to_string(path).map_err(|source| LumenError::Read {
            path: path.clone(),
            source,
        })?),
        None => None,
    };
    let config = config::load(args.config.as_deref())?;
    // The model loads only if --meaning or --answer will use it. The flag wins
    // over the file, and the file over the default.
    let choice = args
        .embedder
        .or(config.embedder)
        .unwrap_or(Embedding::Hashing);
    let model = match (&args.meaning, &args.answer) {
        (None, None) => None,
        _ => Some(embedder(choice)?),
    };
    let ranking = Ranker {
        scorer: scorer.as_ref(),
        like: like.as_deref(),
        meaning: args.meaning.as_deref().zip(model.as_deref()),
    };
    let pipeline = build_pipeline(args, &query);

    // The tokenizer stays a generic parameter of the index, so it still needs a branch.
    if args.stem {
        let index = open(args, Stemming)?;
        let labels = classifier(args, index.tokenizer())?;
        let extras = Extras {
            words: args.words,
            labels: labels.as_ref(),
            question: args.answer.as_deref().zip(model.as_deref()),
            config: &config,
        };
        print(&query, &index, &ranking, &pipeline, format, extras)
    } else {
        let index = open(args, Words)?;
        let labels = classifier(args, index.tokenizer())?;
        let extras = Extras {
            words: args.words,
            labels: labels.as_ref(),
            question: args.answer.as_deref().zip(model.as_deref()),
            config: &config,
        };
        print(&query, &index, &ranking, &pipeline, format, extras)
    }
}

/// The index to search: loaded from `--index`, or built from the files and folders,
/// then saved if `--save` asks for it.
fn open<T: Tokenizer + Default + Sync>(args: &Args, tokenizer: T) -> Result<Index<T>, LumenError> {
    let index = match &args.index {
        Some(path) => store::load(Path::new(path), tokenizer)?,
        None => {
            let jobs = args.jobs.map_or_else(default_jobs, NonZero::get);
            let indexed = index_paths(&args.files, tokenizer, jobs)?;
            for path in &indexed.skipped {
                eprintln!("lumen: skipped {path}: not UTF-8 text");
            }
            indexed.index
        }
    };
    if let Some(path) = &args.save {
        store::save(&index, Path::new(path))?;
    }
    if let Some(path) = &args.stats {
        write_stats(&index, path)?;
    }
    Ok(index)
}

/// Writes the table of documents to `path`, and shows the summary of each folder
/// and the three most similar pairs of documents on standard error, where they
/// never mix with the search results.
#[cfg(feature = "stats")]
fn write_stats<T: Tokenizer>(index: &Index<T>, path: &str) -> Result<(), LumenError> {
    let failed = |source: PolarsError| LumenError::Stats {
        path: path.to_string(),
        source: Box::new(source),
    };
    let mut table = lumen_stats::documents(index).map_err(failed)?;
    lumen_stats::write_table(&mut table, Path::new(path)).map_err(failed)?;
    let summary = lumen_stats::folders(&table).map_err(failed)?;
    eprintln!("{summary}");
    for pair in lumen_stats::similar_pairs(index, 3) {
        eprintln!(
            "similar: {:.3} {} {}",
            pair.similarity, pair.first, pair.second
        );
    }
    Ok(())
}

/// Without the stats feature, `--stats` explains what's missing, as
/// `--embedder minilm` does without its feature.
#[cfg(not(feature = "stats"))]
fn write_stats<T: Tokenizer>(_index: &Index<T>, path: &str) -> Result<(), LumenError> {
    Err(LumenError::Stats {
        path: path.to_string(),
        source: "this lumen was built without the stats feature".into(),
    })
}

/// The classifier that `--classify` trains or `--classifier` loads, saved if
/// `--save-classifier` asks for it; `None` if neither option was given.
fn classifier<T: Tokenizer>(args: &Args, tokenizer: &T) -> Result<Option<Classifier>, LumenError> {
    let classifier = if let Some(folder) = &args.classify {
        let examples = labelled(folder)?;
        let Some(classifier) = Classifier::train(&examples, tokenizer, 1.0) else {
            return Err(LumenError::NoExamples {
                folder: folder.clone(),
            });
        };
        // Four folds need four documents; with fewer, there's no estimate.
        if let Some(evaluation) = cross_validate(&examples, tokenizer, 4, 1.0) {
            eprintln!(
                "classifier: {} documents, labels {}; 4-fold accuracy {:.3}",
                examples.len(),
                classifier.labels().join(", "),
                evaluation.accuracy()
            );
        }
        classifier
    } else if let Some(path) = &args.classifier {
        let classifier = Classifier::load(Path::new(path))?;
        if classifier.tokenizer() != tokenizer.name() {
            return Err(LumenError::Tokenizer {
                path: path.clone(),
                saved: classifier.tokenizer().to_string(),
            });
        }
        classifier
    } else {
        return Ok(None);
    };
    if let Some(path) = &args.save_classifier {
        classifier.save(Path::new(path))?;
    }
    Ok(Some(classifier))
}

/// What to show besides the matches, on standard error.
struct Extras<'a> {
    /// The N most common words in the matches.
    words: Option<usize>,
    /// The classifier to label each match with.
    labels: Option<&'a Classifier>,
    /// A question to answer from the matches, and the embedder that finds the
    /// passages to answer from. The answer replaces the list of matches.
    question: Option<(&'a str, &'a dyn Embedder)>,
    /// The settings --answer reads: how many passages, and which model.
    config: &'a Config,
}

/// How to order the matches: by a scorer, by similarity to a file's words, or
/// by closeness in meaning to a text.
struct Ranker<'a> {
    scorer: &'a dyn Scorer,
    like: Option<&'a str>,
    meaning: Option<(&'a str, &'a dyn Embedder)>,
}

impl Ranker<'_> {
    fn name(&self) -> &'static str {
        match (self.like, self.meaning) {
            (_, Some(_)) => "meaning",
            (Some(_), None) => "similarity",
            (None, None) => self.scorer.name(),
        }
    }

    fn rank<T: Tokenizer>(
        &self,
        query: &Query,
        index: &Index<T>,
    ) -> Result<Vec<(DocId, f64)>, LumenError> {
        let similarities = if let Some((text, embedder)) = self.meaning {
            rank_by_meaning(index, &query.run(index), text, embedder).map_err(|source| {
                LumenError::Embed {
                    embedder: embedder.name().to_string(),
                    source,
                }
            })?
        } else if let Some(text) = self.like {
            index.rank_like(&query.run(index), text)
        } else {
            return Ok(query.ranked(index, self.scorer));
        };
        let mut ranked = Vec::new();
        for (id, similarity) in similarities {
            ranked.push((id, f64::from(similarity)));
        }
        Ok(ranked)
    }
}

fn print<T: Tokenizer>(
    query: &Query,
    index: &Index<T>,
    ranker: &Ranker,
    pipeline: &Pipeline,
    format: &dyn OutputFormat,
    extras: Extras,
) -> Result<(), LumenError> {
    let mut ranked = Vec::new();
    for (id, score) in ranker.rank(query, index)? {
        if let Some(document) = index.document(id) {
            ranked.push((document, score));
        }
    }
    let matches = pipeline.apply(ranked);
    let mut hits = Vec::new();
    for &(document, score) in &matches {
        hits.push(Hit {
            path: document.path(),
            title: document.title(),
            score,
        });
    }
    if let Some((question, embedder)) = extras.question {
        let ids: Vec<DocId> = matches.iter().map(|&(document, _)| document.id()).collect();
        return answer(index, &ids, question, embedder, extras.config);
    }
    let nothing_found = hits.is_empty();
    let report = Report {
        query: query.to_text(),
        ranking: ranker.name(),
        hits,
        searched: index.len(),
    };
    let mut out = io::stdout().lock();
    format.write(&report, &mut out).map_err(LumenError::Write)?;
    if let Some(n) = extras.words {
        // Like the hints below, this goes to standard error, so it never mixes with
        // JSON or CSV output. The words live in the arena until it's dropped here.
        let arena = StrArena::new();
        let documents: Vec<_> = matches.iter().map(|&(document, _)| document).collect();
        let common = common_words(&documents, index.tokenizer(), &arena, n);
        let shown: Vec<String> = common
            .iter()
            .map(|(word, count)| format!("{word} {count}"))
            .collect();
        eprintln!("common words: {}", shown.join(", "));
    }
    if let Some(classifier) = extras.labels {
        // Labels go to standard error too, one line per match.
        for &(document, _) in &matches {
            let best = classifier.best(index.tokenizer(), document.text());
            eprintln!(
                "label: {} {} {:.2}",
                document.path(),
                best.label,
                best.probability
            );
        }
    }
    if nothing_found {
        // Hints go to standard error, so they never mix with JSON or CSV output.
        for term in query.terms() {
            let similar = similar_terms(index, term);
            if !similar.is_empty() {
                eprintln!("hint: {term:?} is not indexed; try {}", similar.join(", "));
            }
        }
    }
    Ok(())
}

/// How many passages the model is given to answer from, unless lumen.toml
/// says otherwise.
const SOURCES: usize = 4;

/// Answers `question` from the passages of the documents `ids` closest to it,
/// and shows the sources the answer cites. Warnings about the citations go to
/// standard error.
fn answer<T: Tokenizer>(
    index: &Index<T>,
    ids: &[DocId],
    question: &str,
    embedder: &dyn Embedder,
    config: &Config,
) -> Result<(), LumenError> {
    let failed = |source| LumenError::Ask { source };
    let k = config.answer.sources.unwrap_or(SOURCES);
    let sources =
        retrieve(index, ids, question, embedder, k).map_err(|source| LumenError::Embed {
            embedder: embedder.name().to_string(),
            source,
        })?;
    let client = config::client(&config.model).map_err(|e| failed(e.into()))?;
    // The model client is async; one small runtime runs it to completion.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| failed(e.into()))?;
    let answer = runtime
        .block_on(ask(&client, question, &sources))
        .map_err(|e| failed(e.into()))?;
    println!("{}", answer.text);
    match &answer.check {
        Check::Cited(numbers) => {
            println!();
            for &n in numbers {
                print_source(n, &sources[n - 1]);
            }
        }
        Check::NotFound => {}
        Check::Uncited => {
            eprintln!("lumen: warning: the answer cites no sources; it may not come from them");
        }
        Check::Unknown(n) => {
            eprintln!("lumen: warning: the answer cites [{n}], which is not one of the sources");
        }
    }
    Ok(())
}

/// One cited source: its number, path and the start of its passage.
fn print_source(n: usize, source: &Source) {
    let start: String = source.text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut shown: String = start.chars().take(60).collect();
    if shown.len() < start.len() {
        shown.push_str("...");
    }
    println!("[{n}] {}: {shown}", source.path);
}

/// Up to five indexed terms that share the longest possible prefix (three
/// characters at least) with `word`, found in the most documents first. A word
/// the index knows has no suggestions.
fn similar_terms<'i, T: Tokenizer>(index: &'i Index<T>, word: &str) -> Vec<&'i str> {
    if !index.search(word).is_empty() {
        return Vec::new();
    }
    let chars: Vec<(usize, char)> = word.char_indices().collect();
    for keep in (3..chars.len()).rev() {
        let prefix = &word[..chars[keep].0];
        let terms = index.terms_with_prefix(prefix);
        if !terms.is_empty() {
            // Most documents first; of equal counts, the alphabetically first.
            let best = top_k(
                terms
                    .into_iter()
                    .map(|(term, documents)| (documents, Reverse(term))),
                5,
            );
            return best.into_iter().map(|(_, Reverse(term))| term).collect();
        }
    }
    Vec::new()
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
