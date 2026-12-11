use std::path::Path;
use std::process::{Command, Output};

/// Runs `lumen` from the workspace folder, so `data/...` paths work. A
/// `LUMEN_CONFIG` set on the machine running the tests is ignored.
fn lumen(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lumen"))
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .env_remove("LUMEN_CONFIG")
        .output()
        .unwrap()
}

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap()
}

#[test]
fn searches_as_before() {
    let output = lumen(&[
        "fog NOT keeper",
        "data/sample.txt",
        "data/second.txt",
        "data/storm.txt",
    ]);
    assert!(output.status.success());
    assert_eq!(
        text(output.stdout),
        "query: (fog AND NOT keeper) (ranked by count)\n    1.00  data/second.txt: Morning comes. The fog lifts from the harbour and the ships go out.\n1 of 3 documents match\n"
    );
}

const ALL: [&str; 3] = ["data/sample.txt", "data/second.txt", "data/storm.txt"];

/// The paths in `lumen`'s output, in order.
fn paths(stdout: Vec<u8>) -> Vec<String> {
    let mut found = Vec::new();
    for line in text(stdout).lines() {
        if let Some(word) = line.split_whitespace().find(|w| w.starts_with("data/")) {
            found.push(word.trim_end_matches(':').to_string());
        }
    }
    found
}

#[test]
fn stemming_finds_plurals() {
    let plain = lumen(&[&["ship"][..], &ALL].concat());
    assert_eq!(paths(plain.stdout), Vec::<String>::new());
    let stemmed = lumen(&[&["ship", "--stem"][..], &ALL].concat());
    assert_eq!(
        paths(stemmed.stdout),
        ["data/sample.txt", "data/second.txt", "data/storm.txt"]
    );
}

#[test]
fn the_ranking_can_be_chosen() {
    let output = lumen(&[&["harbour OR ship", "--stem", "--rank", "tfidf"][..], &ALL].concat());
    let stdout = text(output.stdout);
    assert!(stdout.starts_with("query: (harbour OR ship) (ranked by tfidf)\n"));
    assert!(stdout.contains("    0.18  data/second.txt"));
    let bad = lumen(&[&["fog", "--rank", "loudest"][..], &ALL].concat());
    assert_eq!(bad.status.code(), Some(2));
}

#[test]
fn errors_keep_their_messages_and_exit_codes() {
    let cases: [(&[&str], i32, &str); 3] = [
        (
            &["(fog", "data/sample.txt"],
            2,
            "lumen: bad query: a '(' is never closed\n",
        ),
        (
            &["fog", "data/latin1.txt"],
            1,
            "lumen: cannot read data/latin1.txt: stream did not contain valid UTF-8\n",
        ),
        (
            &["fog", "data/blank.txt"],
            1,
            "lumen: every file was empty\n",
        ),
    ];
    for (args, code, message) in cases {
        let output = lumen(args);
        assert_eq!(output.status.code(), Some(code), "{args:?}");
        assert_eq!(text(output.stderr), message);
    }
}

#[test]
fn clap_reports_usage_mistakes_with_code_2() {
    let output = lumen(&["fog"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(output.stderr).contains("<FILES>..."));
}

#[test]
fn version_comes_from_the_workspace() {
    let output = lumen(&["-V"]);
    assert!(output.status.success());
    assert_eq!(text(output.stdout), "lumen 1.0.0\n");
    // The long form adds what the build can do, for bug reports.
    let long = text(lumen(&["--version"]).stdout);
    assert!(long.starts_with("lumen 1.0.0\ntarget: "), "{long}");
    let embedders = long.lines().last().unwrap();
    if cfg!(feature = "minilm") {
        assert_eq!(embedders, "embedders: hashing, minilm");
    } else {
        assert_eq!(embedders, "embedders: hashing");
    }
}

#[test]
fn formats_are_chosen_by_name() {
    let paths = lumen(&[&["fog", "--format", "paths"][..], &ALL].concat());
    assert_eq!(text(paths.stdout), "data/sample.txt\ndata/second.txt\n");

    let json = lumen(&[&["keeper", "--format", "json"][..], &ALL].concat());
    assert!(text(json.stdout).starts_with(
        "{\"query\":\"keeper\",\"ranking\":\"count\",\"searched\":3,\"hits\":[{\"path\":\"data/sample.txt\""
    ));

    let markdown = lumen(&[&["keeper", "--format", "markdown"][..], &ALL].concat());
    assert!(text(markdown.stdout).starts_with("| Score | Document | Title |\n"));

    let tsv = lumen(&[&["keeper", "--format", "tsv"][..], &ALL].concat());
    assert!(text(tsv.stdout).starts_with("path\ttitle\tscore\ndata/sample.txt\t"));
}

#[test]
fn an_unknown_format_lists_the_known_ones() {
    let output = lumen(&[&["fog", "--format", "xml"][..], &ALL].concat());
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        text(output.stderr),
        "lumen: unknown format \"xml\" (choose from text, json, csv, tsv, paths, folders, markdown)\n"
    );
}

#[test]
fn like_ranks_by_similarity_to_a_file() {
    let output = lumen(&[&["harbour OR keeper", "--like", "data/storm.txt"][..], &ALL].concat());
    let stdout = text(output.stdout);
    assert!(stdout.starts_with("query: (harbour OR keeper) (ranked by similarity)\n"));
    assert!(stdout.contains("    1.00  data/storm.txt"));
    let order = lumen(
        &[
            &[
                "harbour OR keeper",
                "--like",
                "data/storm.txt",
                "--format",
                "paths",
            ][..],
            &ALL,
        ]
        .concat(),
    );
    assert_eq!(
        paths(order.stdout),
        ["data/storm.txt", "data/sample.txt", "data/second.txt"]
    );
    let both = lumen(
        &[
            &["fog", "--like", "data/storm.txt", "--rank", "tfidf"][..],
            &ALL,
        ]
        .concat(),
    );
    assert_eq!(both.status.code(), Some(2));
    let missing = lumen(&[&["fog", "--like", "data/nowhere.txt"][..], &ALL].concat());
    assert_eq!(missing.status.code(), Some(1));
}

#[test]
fn pipeline_options_filter_boost_and_limit() {
    let run = |options: &[&str]| {
        let output = lumen(&[&["gulls OR fog", "--format", "paths"][..], options, &ALL].concat());
        assert_eq!(output.status.code(), Some(0));
        paths(output.stdout)
    };
    assert_eq!(run(&[]), ["data/sample.txt", "data/second.txt"]);
    assert_eq!(
        run(&["--boost-title", "4"]),
        ["data/second.txt", "data/sample.txt"]
    );
    assert_eq!(run(&["--min-words", "20"]), ["data/sample.txt"]);
    assert_eq!(run(&["--max-words", "20"]), ["data/second.txt"]);
    assert_eq!(run(&["--in", "second"]), ["data/second.txt"]);
    assert_eq!(run(&["--top", "1"]), ["data/sample.txt"]);
    assert_eq!(run(&["--top", "0"]), Vec::<String>::new());

    let bad = lumen(&[&["fog", "--boost-title", "-1"][..], &ALL].concat());
    assert_eq!(bad.status.code(), Some(2));
}

#[test]
fn misspelt_words_get_hints() {
    let output = lumen(&[&["harbor AND gull"][..], &ALL].concat());
    assert!(output.status.success());
    assert!(text(output.stdout).ends_with("0 of 3 documents match\n"));
    assert_eq!(
        text(output.stderr),
        "hint: \"harbor\" is not indexed; try harbour\n\
         hint: \"gull\" is not indexed; try gulls\n"
    );
}

#[test]
fn hints_never_reach_standard_output() {
    let output = lumen(&[&["harbor", "--format", "json"][..], &ALL].concat());
    assert!(text(output.stdout).starts_with('{'));
    assert!(text(output.stderr).starts_with("hint: "));
}

#[test]
fn the_limit_keeps_the_best() {
    let all = lumen(&[&["the", "--boost-title", "2"][..], &ALL].concat());
    let top = lumen(&[&["the", "--boost-title", "2", "--top", "2"][..], &ALL].concat());
    assert_eq!(paths(top.stdout), paths(all.stdout)[..2]);
}

#[test]
fn unicode_words_match_however_they_are_written() {
    // The file spells "café" with a combining accent, and "Straße" with "ß".
    for query in [
        "CAFÉ",
        "strasse",
        "STRASSE",
        "Οδυσσεας",
        "οδυσσεασ",
        "λιμάνι OR λιμανι",
    ] {
        let output = lumen(&[query, "data/unicode.txt"]);
        assert_eq!(paths(output.stdout), ["data/unicode.txt"], "{query}");
    }
}

#[test]
fn documents_can_be_filtered_by_a_pattern() {
    let output = lumen(&[&["fog", "--matching", r"keeper|st(orm|ar)"][..], &ALL].concat());
    assert_eq!(paths(output.stdout), ["data/sample.txt"]);
}

#[test]
fn a_bad_pattern_is_a_usage_error() {
    let output = lumen(&[&["fog", "--matching", "(fog"][..], &ALL].concat());
    assert_eq!(output.status.code(), Some(2));
    let stderr = text(output.stderr);
    assert!(
        stderr.contains("invalid value '(fog' for '--matching <PATTERN>'"),
        "{stderr}"
    );
    assert!(stderr.contains("unclosed group"), "{stderr}");
}

#[test]
fn folders_are_searched_and_non_utf8_files_in_them_skipped() {
    let output = lumen(&["fog", "data"]);
    assert!(output.status.success());
    assert_eq!(paths(output.stdout), ["data/sample.txt", "data/second.txt"]);
    assert_eq!(
        text(output.stderr),
        "lumen: skipped data/latin1.txt: not UTF-8 text\n"
    );
}

#[test]
fn a_saved_index_gives_the_same_results() {
    let folder = tempfile::tempdir().unwrap();
    let saved = folder.path().join("index.json");
    let saved = saved.to_str().unwrap();
    let built = lumen(&["harbour OR fog", "data", "--save", saved]);
    assert!(built.status.success());
    let loaded = lumen(&["harbour OR fog", "--index", saved]);
    assert!(loaded.status.success());
    assert_eq!(text(loaded.stdout), text(built.stdout));
    assert_eq!(text(loaded.stderr), "");
}

#[test]
fn a_saved_index_remembers_its_tokenizer() {
    let folder = tempfile::tempdir().unwrap();
    let saved = folder.path().join("index.json");
    let saved = saved.to_str().unwrap();
    assert!(
        lumen(&["ship", "--stem", "data/sample.txt", "--save", saved])
            .status
            .success()
    );
    let output = lumen(&["ship", "--index", saved]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        text(output.stderr)
            .ends_with("was built with the stemming tokenizer; search it with that one\n")
    );
    let stemmed = lumen(&["ship", "--stem", "--index", saved]);
    assert_eq!(paths(stemmed.stdout), ["data/sample.txt"]);
}

#[test]
fn a_file_that_is_not_an_index_is_rejected() {
    let output = lumen(&["fog", "--index", "data/sample.txt"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(text(output.stderr).starts_with("lumen: data/sample.txt is not a Lumen index: "));
}

#[test]
fn files_and_an_index_cannot_be_combined() {
    let output = lumen(&["fog", "data/sample.txt", "--index", "index.json"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn matches_can_be_counted_by_folder() {
    let output = lumen(&["fog", "library", "--format", "folders"]);
    assert!(output.status.success());
    assert_eq!(
        text(output.stdout),
        "query: fog (ranked by count)\n\
         \x20   4.00  library/ (3 matches)\n\
         \x20   3.00    coast/ (2 matches)\n\
         \x20   1.00      lighthouse/ (1 match)\n\
         \x20   1.00    inland/ (1 match)\n\
         3 of 5 documents match\n"
    );
}

#[test]
fn folders_work_with_the_other_options() {
    let output = lumen(&["river", "library", "--format", "folders", "--in", "mill"]);
    assert_eq!(
        text(output.stdout),
        "query: river (ranked by count)\n\
         \x20   1.00  library/ (1 match)\n\
         \x20   1.00    inland/ (1 match)\n\
         \x20   1.00      mill/ (1 match)\n\
         1 of 5 documents match\n"
    );
    let loose = lumen(&["fog", "data/second.txt", "--format", "folders"]);
    assert_eq!(
        text(loose.stdout),
        "query: fog (ranked by count)\n\
         \x20   1.00  data/ (1 match)\n\
         1 of 1 documents match\n"
    );
}

#[test]
fn the_number_of_jobs_never_changes_the_results() {
    let run =
        |jobs: &str| text(lumen(&["harbour OR fog", "data", "library", "--jobs", jobs]).stdout);
    let one = run("1");
    assert!(one.contains("6 of 9 documents match"), "{one}");
    for jobs in ["2", "4", "64"] {
        assert_eq!(run(jobs), one, "{jobs} jobs");
    }
}

#[test]
fn zero_jobs_is_a_usage_error() {
    let output = lumen(&["fog", "data", "--jobs", "0"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(output.stderr).contains("--jobs"));
}

#[test]
fn words_shows_the_most_common_words_on_standard_error() {
    let output = lumen(&["fog AND harbour", "data", "library", "--words", "3"]);
    assert!(output.status.success());
    assert!(text(output.stdout).starts_with("query: (fog AND harbour)"));
    assert_eq!(
        text(output.stderr),
        "lumen: skipped data/latin1.txt: not UTF-8 text\ncommon words: the 7, fog 3, harbour 2\n"
    );
}

#[cfg(feature = "stats")]
#[test]
fn writes_statistics_beside_the_results() {
    let folder = tempfile::tempdir().unwrap();
    let table = folder.path().join("stats.csv");
    let output = lumen(&["fog", "library", "--stats", table.to_str().unwrap()]);
    assert!(output.status.success());
    let csv = std::fs::read_to_string(&table).unwrap();
    assert!(csv.starts_with("path,folder,title,words,terms,variety\n"));
    assert_eq!(csv.lines().count(), 6);
    // The summary goes to standard error, so the results are unchanged.
    let errors = text(output.stderr);
    assert!(errors.contains("library/inland/mill"));
    assert!(
        errors.contains(
            "similar: 0.684 library/coast/harbour.txt library/coast/lighthouse/keeper.md\n"
        )
    );
    assert!(text(output.stdout).ends_with("3 of 5 documents match\n"));
}

#[cfg(feature = "stats")]
#[test]
fn statistics_need_a_csv_or_parquet_file() {
    let output = lumen(&["fog", "library", "--stats", "stats.txt"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text(output.stderr),
        "lumen: cannot write statistics to stats.txt: the file name should end in .csv or .parquet\n"
    );
}

#[test]
fn labels_matches_with_a_trained_classifier() {
    let folder = tempfile::tempdir().unwrap();
    let saved = folder.path().join("topics.json");
    let saved = saved.to_str().unwrap();
    let output = lumen(&[
        "fog",
        "library",
        "--classify",
        "topics",
        "--save-classifier",
        saved,
    ]);
    assert!(output.status.success());
    let errors = text(output.stderr);
    assert!(errors.starts_with(
        "classifier: 48 documents, labels farm, sea, weather; 4-fold accuracy 0.896\n"
    ));
    assert!(errors.contains("label: library/coast/harbour.txt sea 0.94\n"));
    // Labels go to standard error, so the results are as before.
    assert!(text(output.stdout).ends_with("3 of 5 documents match\n"));

    // The saved classifier gives the same labels, without training.
    let output = lumen(&["fog", "library", "--classifier", saved]);
    assert!(output.status.success());
    let reloaded = text(output.stderr);
    assert!(!reloaded.contains("classifier:"));
    assert!(reloaded.contains("label: library/coast/harbour.txt sea 0.94\n"));

    // It must be used with the tokenizer it was trained with.
    let output = lumen(&["fog", "library", "--classifier", saved, "--stem"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn classifier_mistakes_are_reported() {
    let empty = tempfile::tempdir().unwrap();
    let output = lumen(&[
        "fog",
        "library",
        "--classify",
        empty.path().to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(output.stderr).contains("has no labelled documents"));

    let output = lumen(&["fog", "library", "--save-classifier", "x.json"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn meaning_ranks_matches_with_an_embedder() {
    let run = |options: &[&str]| lumen(&[&["harbour OR keeper"][..], options, &ALL].concat());
    let ranked = run(&["--meaning", "a storm at sea", "--format", "paths"]);
    assert_eq!(ranked.status.code(), Some(0));
    assert_eq!(paths(ranked.stdout)[0], "data/storm.txt");
    let shown = run(&["--meaning", "a storm at sea"]);
    assert!(text(shown.stdout).starts_with("query: (harbour OR keeper) (ranked by meaning)\n"));
    // An embedder without --meaning, or --meaning with another ranking, is a
    // usage mistake.
    assert_eq!(run(&["--embedder", "hashing"]).status.code(), Some(2));
    let both = run(&["--meaning", "fog", "--like", "data/storm.txt"]);
    assert_eq!(both.status.code(), Some(2));
}

#[cfg(not(feature = "stats"))]
#[test]
fn statistics_need_their_feature() {
    let output = lumen(&["fog", "library", "--stats", "stats.csv"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text(output.stderr),
        "lumen: cannot write statistics to stats.csv: \
         this lumen was built without the stats feature\n"
    );
}

#[cfg(not(feature = "minilm"))]
#[test]
fn minilm_needs_its_feature() {
    let output = lumen(
        &[
            &["fog", "--meaning", "mist", "--embedder", "minilm"][..],
            &ALL,
        ]
        .concat(),
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text(output.stderr),
        "lumen: cannot compute embeddings with minilm: \
         this lumen was built without the minilm feature\n"
    );
}

/// Runs `lumen` with the model settings pointing at `server`.
fn lumen_with_model(server: &lumen_llm::fake::FakeServer, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lumen"))
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .env("LLM_BASE_URL", server.url())
        .env("LLM_MODEL", "test-model")
        .env_remove("LUMEN_CONFIG")
        .env_remove("LLM_API_KEY")
        .env_remove("LLM_REASONING_EFFORT")
        .output()
        .unwrap()
}

#[test]
fn answers_cite_their_sources() {
    use lumen_llm::fake::{FakeReply, FakeServer};
    let server = FakeServer::start(vec![FakeReply::text(
        "The keeper waits for morning [1], and no ships leave [1].",
    )]);
    let output = lumen_with_model(
        &server,
        &[
            &["keeper", "--answer", "What does the keeper do?"][..],
            &ALL,
        ]
        .concat(),
    );
    assert_eq!(output.status.code(), Some(0));
    let stdout = text(output.stdout);
    assert!(
        stdout
            .starts_with("The keeper waits for morning [1], and no ships leave [1].\n\n[1] data/"),
        "{stdout}"
    );
    assert_eq!(stdout.lines().filter(|l| l.starts_with('[')).count(), 1);
    let sent = &server.requests()[0]["messages"][1]["content"];
    assert!(
        sent.as_str()
            .unwrap()
            .ends_with("Question: What does the keeper do?")
    );
}

#[test]
fn doubtful_citations_are_warned_about() {
    use lumen_llm::fake::{FakeReply, FakeServer};
    let server = FakeServer::start(vec![
        FakeReply::text("The keeper counts ships."),
        FakeReply::text("The keeper counts ships [9]."),
    ]);
    let ask = || {
        lumen_with_model(
            &server,
            &[&["keeper", "--answer", "What?"][..], &ALL].concat(),
        )
    };
    assert_eq!(
        text(ask().stderr),
        "lumen: warning: the answer cites no sources; it may not come from them\n"
    );
    assert_eq!(
        text(ask().stderr),
        "lumen: warning: the answer cites [9], which is not one of the sources\n"
    );
}

#[test]
fn no_matches_means_no_question_to_the_model() {
    use lumen_llm::fake::FakeServer;
    let server = FakeServer::start(vec![]);
    let output = lumen_with_model(
        &server,
        &[&["whale", "--answer", "Any whales?"][..], &ALL].concat(),
    );
    assert_eq!(text(output.stdout), "The documents don't say.\n");
    assert!(server.requests().is_empty());
}

#[test]
fn model_problems_are_errors() {
    let output = Command::new(env!("CARGO_BIN_EXE_lumen"))
        .args([&["fog", "--answer", "Why?"][..], &ALL].concat())
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .env_remove("LUMEN_CONFIG")
        .env_remove("LLM_MODEL")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text(output.stderr),
        "lumen: cannot get an answer from the model: \
         set LLM_MODEL, or name a model in the [model] section of lumen.toml\n"
    );
    let both = lumen(&[&["fog", "--answer", "Why?", "--format", "json"][..], &ALL].concat());
    assert_eq!(both.status.code(), Some(2));
}

/// Writes a configuration file into a temporary folder.
fn config_file(text: &str) -> (tempfile::TempDir, String) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("lumen.toml");
    std::fs::write(&path, text).unwrap();
    let path = path.to_str().unwrap().to_string();
    (folder, path)
}

#[test]
fn the_configuration_file_chooses_the_model_and_the_sources() {
    use lumen_llm::fake::{FakeReply, FakeServer};
    let server = FakeServer::start(vec![FakeReply::text("The keeper waits [1].")]);
    let (_folder, path) = config_file(
        "embedder = \"hashing\"\n\n[answer]\nsources = 1\n\n[model]\nname = \"model-from-file\"\n",
    );
    let output = Command::new(env!("CARGO_BIN_EXE_lumen"))
        .args(
            [
                &["keeper", "--answer", "What?", "--config", &path][..],
                &ALL,
            ]
            .concat(),
        )
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .env("LLM_BASE_URL", server.url())
        .env_remove("LLM_MODEL")
        .env_remove("LUMEN_CONFIG")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", text(output.stderr));
    let sent = &server.requests()[0];
    assert_eq!(sent["model"], "model-from-file");
    let user = sent["messages"][1]["content"].as_str().unwrap();
    assert_eq!(user.matches("<source id=").count(), 1);
}

#[test]
fn keys_and_mistakes_in_the_configuration_are_refused() {
    let run = |file: &str| {
        let (_folder, path) = config_file(file);
        lumen(&[&["fog", "--config", &path][..], &ALL].concat())
    };
    let with_key = run("[model]\nname = \"m\"\napi_key = \"sk-not-real\"\n");
    assert_eq!(with_key.status.code(), Some(2));
    let message = text(with_key.stderr);
    assert!(
        message.ends_with(
            "is not a valid Lumen configuration: \
             it contains an API key; remove it, and set LLM_API_KEY instead\n"
        ),
        "{message}"
    );
    assert!(!message.contains("sk-not-real"));
    let typo = run("embeder = \"minilm\"\n");
    assert_eq!(typo.status.code(), Some(2));
    assert!(text(typo.stderr).contains("unknown field `embeder`"));
    let missing = lumen(&[&["fog", "--config", "no-such.toml"][..], &ALL].concat());
    assert_eq!(missing.status.code(), Some(1));
    assert!(text(missing.stderr).starts_with("lumen: cannot read no-such.toml"));
}
