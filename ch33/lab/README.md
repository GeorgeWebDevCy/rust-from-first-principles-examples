# Lumen

Lumen searches plain-text and Markdown files with a small query language, ranks
what it finds, and can answer questions about them with a language model, citing
the passages it used. It was built, one chapter at a time, in *Rust from First
Principles*.

## Install

Download the archive for your system from the releases page, check it against
`SHA256SUMS`, and put `lumen` (or `lumen.exe`) somewhere on your `PATH`:

```text
$ sha256sum --check --ignore-missing SHA256SUMS
lumen-1.0.0-x86_64-unknown-linux-gnu.tar.gz: OK
```

Or build it from source with Rust 1.96 or later:

```text
$ cargo install --path lumen-cli
$ cargo install --path lumen-cli --features minilm   # with the MiniLM embedder
```

## Search

```text
$ lumen "fog AND NOT keeper" library
$ lumen "ships OR harbour" library --rank tfidf --top 3
$ lumen "fog" library --format json
$ lumen "fog OR ships" library --meaning "vessels in the dark"
```

The query language has `AND` (or just a space), `OR`, `NOT` and parentheses.
`lumen --help` lists every option.

## Answer questions

`--answer` finds the passages closest to a question among the matches, gives them
to a language model, and prints the answer with the sources it cites:

```text
$ export LLM_MODEL=qwen3.5:2b
$ lumen "keeper OR fog" library --answer "When does the keeper light the lamp?"
```

Any server that speaks the chat-completions protocol works: a local one, such as
Ollama at its default address, or a hosted service, with `LLM_BASE_URL` and
`LLM_API_KEY`. Check the answers against their sources: a model can misread them.

## Settings

Settings you'd otherwise repeat go in `lumen.toml`, in the folder you search
from; `--config FILE` or the `LUMEN_CONFIG` variable names another file.
`lumen.example.toml` describes every setting. Flags override the file, and the
`LLM_*` variables override its `[model]` section. Keep keys out of it: set
`LLM_API_KEY` instead, and Lumen refuses a file that contains one.

## Exit codes

| Code | Meaning |
|---:|---|
| 0 | Success, including a search that matched nothing |
| 1 | Something failed: a file, the index, the model |
| 2 | A mistake in the command, the query or the configuration |

## Licence

MIT. See `LICENSE`. Changes are listed in `CHANGELOG.md`.
