# Changelog

All notable changes to Lumen are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and Lumen follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.0.0] - 2027-02-16

The first stable release: the command-line options, the configuration file and
the saved index format won't change incompatibly before 2.0.0.

### Added

- `lumen.toml` for settings that would otherwise be repeated on every command:
  the embedder, how many passages `--answer` uses, and the model. `--config FILE`
  and `LUMEN_CONFIG` name another file. A file with an API key is refused.
- `lumen --version` shows the target and the embedders the build includes;
  `lumen -V` shows the version alone.
- Release archives for Linux, macOS and Windows, with SHA-256 checksums.

### Changed

- The model for `--answer` can come from `lumen.toml` as well as `LLM_MODEL`.

## [0.23.0] - 2026-12-11

### Added

- `--answer QUESTION`: answers from the passages closest to the question, citing
  them, with a warning when the citations can't be trusted.

## [0.22.0] - 2026-12-11

### Added

- `--meaning TEXT` and `--embedder`: rank matches by meaning, with feature hashing
  or the MiniLM model.

Earlier versions were built chapter by chapter in *Rust from First Principles*;
each chapter's lab records what it added.
