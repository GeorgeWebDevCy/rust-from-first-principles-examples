# Rust from First Principles: Code Companion

Every program, exercise solution and lab from *Rust from First Principles: A Complete
Course in Safe Systems, Concurrency and AI* by George Nicolaou.

The book is published as a series of three volumes, with chapters numbered
continuously across them:

| Volume | Chapters |
|---|---|
| Volume 1: Foundations and Ownership | 1–12 |
| Volume 2: Abstraction and Concurrency | 13–24 |
| Volume 3: Advanced Rust and AI | 25–33 |

Each chapter has its own folder. Each program is a small Cargo package with tests that
check its output, so what the book prints is what you'll see.

## Setup (Windows, macOS, Linux)

1. Install Rust with rustup from <https://rustup.rs>. Chapter 1 and Appendix A walk
   through it for each operating system.
   - **Windows:** rustup offers to install the Visual Studio C++ build tools that Rust
     needs for linking. Accept that option.
   - **macOS:** if you haven't already, run `xcode-select --install` for the linker.
   - **Linux:** install your distribution's C build tools (for example `build-essential`
     on Debian/Ubuntu).
2. Clone this repository and open a terminal in it. The `rust-toolchain.toml` file makes
   rustup use the exact compiler version the book was tested with (Rust 1.96.0). rustup
   downloads it the first time you run `cargo`.

## Run and test

```text
cargo run -p hello              # Chapter 1's first program
cargo run -p greet -- Ada       # pass arguments after --
cargo test --workspace          # every program and lesson
cargo clippy --workspace --all-targets
cargo fmt --all --check
```

## Chapter 1: Why Rust?

| Package | What it shows | Run |
|---|---|---|
| `ch01/hello` | The program `cargo new` creates | `cargo run -p hello` |
| `ch01/greet` | Reading a command-line argument | `cargo run -p greet -- Ada` |
| `ch01/scores` | The tidy version after clippy's advice | `cargo run -p scores` |
| `ch01/lint-demo` | An untidy program for clippy to criticise (outside the workspace) | `cargo clippy --manifest-path ch01/lint-demo/Cargo.toml` |
| `ch01/compile-fail` | Programs the compiler must reject, with their exact errors in `tests/ui/*.stderr` | `cargo test -p ch01-compile-fail` |
| `ch01/fixes` | Working versions of those programs | `cargo run -p ch01-fixes --bin dangling_fixed` |
| `ch01/exercises` | Exercise solutions (3, 5, 6; Exercise 2 is in `compile-fail`) | `cargo run -p ch01-exercises --bin two_names -- Ada Lovelace` |

The compile-fail tests use [trybuild](https://crates.io/crates/trybuild). If a newer
compiler words an error differently, the test fails on purpose. The book's text is
checked against these files.

## Chapter 2: A Tour of Rust

Lumen's first version, built in three stages. Run them from the repository root.

| Package | What it shows | Run |
|---|---|---|
| `ch02/count` | Reading a file, counting words, unit tests | `cargo run -p lumen-count -- ch02/sample.txt` |
| `ch02/freq` | `HashMap` word frequencies, iterators, `Result` and `?` | `cargo run -p lumen-freq -- ch02/sample.txt` |
| `ch02/lumen` | Command-line options with the `clap` crate | `cargo run -p lumen -- ch02/sample.txt --top 3` |
| `ch02/exercises` | Exercise solutions | `cargo test -p ch02-exercises` |
| `ch02/lab` | Lab 2: several files with combined counts | `cargo run -p lumen-lab -- ch02/sample.txt ch02/second.txt` |

## Chapter 3: Values, Types and Memory

| Package | What it shows | Run |
|---|---|---|
| `ch03/integers` | Integer types, literals, division, checked/wrapping/saturating arithmetic | `cargo run -p ch03-integers` |
| `ch03/overflow` | Overflow panics in debug builds and wraps in release builds | `cargo run -p ch03-overflow -- 250` (try `--release`) |
| `ch03/floats` | `f32`/`f64`, rounding, infinity, NaN, sorting with `total_cmp` | `cargo run -p ch03-floats` |
| `ch03/chars` | `bool`, `char` and UTF-8 | `cargo run -p ch03-chars` |
| `ch03/conversions` | `as`, `From`/`Into`, `TryFrom`, parsing | `cargo run -p ch03-conversions` |
| `ch03/compound` | Tuples, arrays and slices | `cargo run -p ch03-compound` |
| `ch03/index` | `get` versus indexing out of bounds | `cargo run -p ch03-index -- 7` |
| `ch03/layout` | Sizes of types in memory (64-bit platforms) | `cargo run -p ch03-layout` |
| `ch03/compile-fail` | Type errors the compiler rejects (trybuild), and a constant index that only `cargo build` rejects (`ch03/build-fail`) | `cargo test -p ch03-compile-fail` |
| `ch03/exercises` | Exercise solutions | `cargo test -p ch03-exercises` |
| `ch03/lab` | Lab 3: the `inspect` byte viewer | `cargo run -p inspect -- 300` |

## Chapter 4: Expressions, Control Flow and Functions

| Package | What it shows | Run |
|---|---|---|
| `ch04/expressions` | Blocks and `if` as expressions, shadowing, scopes | `cargo run -p ch04-expressions` |
| `ch04/loops` | `loop` with a value, `while`, `for` over ranges, `continue`, labels | `cargo run -p ch04-loops` |
| `ch04/matching` | `match` with literals, ranges, tuples, bindings and guards | `cargo run -p ch04-matching` |
| `ch04/functions` | Parameters, early returns and the never type `!` | `cargo run -p ch04-functions -- x` |
| `ch04/compile-fail` | Errors for missing `else`, mismatched branches, a stray semicolon, non-exhaustive `match` and more | `cargo test -p ch04-compile-fail` |
| `ch04/exercises` | Exercise solutions | `cargo test -p ch04-exercises` |
| `ch04/lab` | Lab 4: the `calc` calculator | `cargo run -p calc -- "1 + 2 * 3"` |

## Chapter 5: Ownership and Moves

| Package | What it shows | Run |
|---|---|---|
| `ch05/moves` | Moves in assignment, calls and returns; `clone` | `cargo run -p ch05-moves` |
| `ch05/copy` | `Copy` types and `derive(Clone, Copy)` | `cargo run -p ch05-copy` |
| `ch05/drop` | When values are dropped, made visible with `Drop` | `cargo run -p ch05-drop` |
| `ch05/collections` | Partial moves, `pop`, `remove`, `mem::replace`, consuming loops | `cargo run -p ch05-collections` |
| `ch05/compile-fail` | Use after move, moves in loops, moving out of an index, `Copy` with a `String` field | `cargo test -p ch05-compile-fail` |
| `ch05/exercises` | Exercise solutions, including the drop-order quiz | `cargo run -p ch05-exercises --bin drop_quiz` |
| `ch05/lab` | Lab 5: the ownership workbook, checked with trybuild | `cargo test -p ch05-workbook` |

## Chapter 6: References and Borrowing

| Package | What it shows | Run |
|---|---|---|
| `ch06/shared` | Shared references, dereferencing, deref coercion | `cargo run -p ch06-shared` |
| `ch06/mutable` | Mutable references, borrow lengths, reborrowing | `cargo run -p ch06-mutable` |
| `ch06/loops` | Borrowing in `for` loops, collecting changes, `retain`, `iter_mut` | `cargo run -p ch06-loops` |
| `ch06/compile-fail` | E0499, E0502, E0594, E0596, E0507, plus Exercise 1's fragments | `cargo test -p ch06-compile-fail` |
| `ch06/exercises` | Exercise solutions | `cargo test -p ch06-exercises` |
| `ch06/lab-start` | Lab 6 starting point: Lumen with sixteen unnecessary copies | `cargo run -p lumen-cloned -- ch02/sample.txt` |
| `ch06/lab` | Lab 6 solution: the same Lumen, borrowing instead | `cargo run -p lumen-borrowed -- ch02/sample.txt ch02/second.txt` |

## Chapter 7: Lifetimes

| Package | What it shows | Run |
|---|---|---|
| `ch07/longest` | Lifetime annotations on functions; elision; relationships between inputs | `cargo run -p ch07-longest` |
| `ch07/excerpt` | A struct that holds a reference, and a method returning `&'a str` | `cargo run -p ch07-excerpt` |
| `ch07/statics` | `'static`, string literals, `const` and `static` | `cargo run -p ch07-statics` |
| `ch07/compile-fail` | E0106, E0597, E0716, E0515 and the cases from the exercises | `cargo test -p ch07-compile-fail` |
| `ch07/exercises` | Exercise solutions | `cargo test -p ch07-exercises` |
| `ch07/lab` | Lab 7: Lumen's zero-copy tokenizer | `cargo run -p lumen-tokens -- ch02/sample.txt keeper` |

## Chapter 8: Structs and Methods

| Package | What it shows | Run |
|---|---|---|
| `ch08/structs` | Named-field, tuple and unit structs; shorthand, update syntax, destructuring | `cargo run -p ch08-structs` |
| `ch08/methods` | Associated functions, constants, `&self`, `&mut self` and `self` | `cargo run -p ch08-methods` |
| `ch08/builder` | The builder pattern and `Default` | `cargo run -p ch08-builder` |
| `ch08/visibility` | Private fields protecting an invariant | `cargo run -p ch08-visibility` |
| `ch08/compile-fail` | Missing fields, private fields, `&self` vs `&mut self`, consuming methods, newtypes | `cargo test -p ch08-compile-fail` |
| `ch08/exercises` | Exercise solutions | `cargo test -p ch08-exercises` |
| `ch08/lab` | Lab 8: Lumen's `Document` and inverted `Index` | `cargo run -p lumen-index -- the ch02/sample.txt ch02/second.txt` |

## Chapter 9: Enums and Pattern Matching

| Package | What it shows | Run |
|---|---|---|
| `ch09/shapes` | Enums with and without data, methods, explicit discriminants, size | `cargo run -p ch09-shapes` |
| `ch09/options` | `Option`, its methods and `?` | `cargo run -p ch09-options` |
| `ch09/control` | `while let`, `let else`, `if let` and `matches!` | `cargo run -p ch09-control` |
| `ch09/patterns` | Destructuring, ranges, guards, slice patterns and binding modes | `cargo run -p ch09-patterns` |
| `ch09/states` | A state machine that makes invalid states unrepresentable | `cargo run -p ch09-states` |
| `ch09/compile-fail` | Non-exhaustive matches, refutable `let`, diverging `else`, moves in patterns, recursive types | `cargo test -p ch09-compile-fail` |
| `ch09/exercises` | Exercise solutions | `cargo test -p ch09-exercises` |
| `ch09/lab` | Lab 9: a query language (`AND`, `OR`, `NOT`, parentheses) for Lumen | `cd ch09/lab && cargo run -- "fog NOT keeper" data/sample.txt data/second.txt data/storm.txt` |

## Chapter 10: Error Handling

| Package | What it shows | Run |
|---|---|---|
| `ch10/panics` | `assert!`, `expect` and an index panic (pass `7` to see it) | `cargo run -p ch10-panics -- 7` |
| `ch10/results` | `Result`, its methods, `map_err` and `?` | `cargo run -p ch10-results` |
| `ch10/custom` | An error enum with `Display`, `Error`, `source` and `From` | `cargo run -p ch10-custom` |
| `ch10/boxed` | `Box<dyn Error>` and `main` returning `Result` | `cd ch02 && cargo run -p ch10-boxed -- sample.txt` |
| `ch10/libraries` | The same errors with `thiserror` and `anyhow` | `cargo run -p ch10-libraries` |
| `ch10/compile-fail` | `?` in the wrong place, missing `From`, unused `Result`, the orphan rule | `cargo test -p ch10-compile-fail` |
| `ch10/exercises` | Exercise solutions | `cargo test -p ch10-exercises` |
| `ch10/lab` | Lab 10: Lumen's `LumenError`, one place for reporting and exit codes | `cd ch10/lab && cargo run -- "(fog" data/sample.txt` |

## Chapter 11: Crates, Modules and Packages

| Package | What it shows | Run |
|---|---|---|
| `ch11/modules` | Inline modules, paths, `use`, `pub use`, `pub(super)` and `pub(crate)` | `cargo run -p ch11-modules` |
| `ch11/files` | A library split across files, used by its own binary, with doctests | `cargo run -p ch11-files` |
| `ch11/features` | An optional Cargo feature, `loud` | `cargo run -p ch11-features --features loud` |
| `ch11/compile-fail` | Private items, bad imports, missing module files, too many `super`s, feature-gated items | `cargo test -p ch11-compile-fail` |
| `ch11/exercises` | Exercise solutions | `cargo test -p ch11-exercises` |
| `ch11/lab` | Lab 11: Lumen as its own workspace, `lumen-core` (library) and `lumen-cli` (the `lumen` program) | `cd ch11/lab && cargo run -- "fog NOT keeper" data/sample.txt data/second.txt data/storm.txt` |

`ch11/lab` is a separate workspace (excluded from the top-level one), so run its
commands from inside that folder: `cargo test`, `cargo doc --open`.

## Chapter 12: Testing and Tooling

| Package | What it shows | Run |
|---|---|---|
| `ch12/unit` | Unit tests: assertions, `should_panic`, `Result` tests, ignored tests | `cargo test -p ch12-unit` |
| `ch12/integration` | Integration tests in `tests/`, with a shared helper module | `cargo test -p ch12-integration` |
| `ch12/properties` | Property tests with proptest, and a bug that only a good generator finds | `cargo test -p ch12-properties` (add `-- --ignored` to see it fail) |
| `ch12/benchmarks` | A criterion benchmark: linear against binary search | `cargo bench -p ch12-benchmarks` |
| `ch12/compile-fail` | `assert_eq!` on types without `Debug` or `PartialEq` | `cargo test -p ch12-compile-fail` |
| `ch12/exercises` | Exercise solutions | `cargo test -p ch12-exercises` |
| `ch12/lab` | Lab 12: Lumen 0.3.0 with public-interface tests, property tests, a benchmark and a CI workflow | `cd ch12/lab && cargo test && cargo bench` |

`ch12/lab` is a separate workspace, like `ch11/lab`.

## Chapter 13: Traits and Generics

| Package | What it shows | Run |
|---|---|---|
| `ch13/traits` | A trait with required and default methods, unit structs, bounds, `impl Trait` and `where` | `cargo run -p ch13-traits` |
| `ch13/generics` | Generic functions, structs, enums and conditional methods; turbofish; monomorphisation | `cargo run -p ch13-generics` |
| `ch13/associated` | Associated constants and types, units as types with `PhantomData`, `From<T>` | `cargo run -p ch13-associated` |
| `ch13/orphan` | Local traits for foreign types, a blanket implementation and the newtype pattern | `cargo run -p ch13-orphan` |
| `ch13/compile-fail` | Missing methods and bounds, unmet bounds, derive's extra bounds, orphan and overlapping implementations | `cargo test -p ch13-compile-fail` |
| `ch13/exercises` | Exercise solutions | `cargo test -p ch13-exercises` |
| `ch13/lab` | Lab 13: Lumen 0.4.0 with `Tokenizer` and `Scorer` traits, a generic index and ranked results | `cd ch13/lab && cargo run -- "harbour OR ship" --stem --rank tfidf data/sample.txt data/second.txt data/storm.txt` |

`ch13/lab` is a separate workspace, like `ch11/lab`.

## Chapter 14: Trait Objects and Dynamic Dispatch

| Package | What it shows | Run |
|---|---|---|
| `ch14/objects` | `&dyn Shape`, mixed collections of `Box<dyn Shape>`, a type chosen at run time, fat-pointer sizes | `cargo run -p ch14-objects` |
| `ch14/compat` | Dyn compatibility, with `where Self: Sized` on generic methods and constructors | `cargo run -p ch14-compat` |
| `ch14/impl-trait` | `impl Trait` in return position, and `Box<dyn Iterator>` when the type varies | `cargo run -p ch14-impl-trait` |
| `ch14/benchmarks` | Static against dynamic dispatch | `cargo bench -p ch14-benchmarks` |
| `ch14/compile-fail` | Dyn-incompatible traits, mixed and unsized vectors, two types behind one `impl Trait`, a borrowed value in a `Box<dyn Trait>` | `cargo test -p ch14-compile-fail` |
| `ch14/exercises` | Exercise solutions | `cargo test -p ch14-exercises` |
| `ch14/lab` | Lab 14: Lumen 0.5.0 with a registry of output formats and a scorer chosen at run time | `cd ch14/lab && cargo run -- keeper --format json data/sample.txt data/storm.txt` |

`ch14/lab` is a separate workspace, like `ch11/lab`.

## Chapter 15: The Standard Traits

| Folder | What it shows | Run it |
|---|---|---|
| `ch15/formatting` | `Display` honouring width, alignment and precision; a hand-written `Debug` that hides a password; derived `{:?}` and `{:#?}` | `cargo run -p ch15-formatting` |
| `ch15/operators` | `Add`, `Sub`, `Neg`, `Mul` with a different right-hand side, `AddAssign`, and `Index`/`IndexMut` on a grid | `cargo run -p ch15-operators` |
| `ch15/comparison` | `PartialEq`/`Eq`, `Hash` that agrees with a case-insensitive `Eq`, derived and hand-written `Ord`, NaN and `total_cmp` | `cargo run -p ch15-comparison` |
| `ch15/conversions` | `From`/`Into`, `TryFrom`/`TryInto`, `FromStr`, `Default`, `AsRef` and `Borrow` | `cargo run -p ch15-conversions` |
| `ch15/deref-drop` | A sorted wrapper with `Deref` but no `DerefMut`; drop order, `drop`, and a guard | `cargo run -p ch15-deref-drop` |
| `ch15/compile-fail` | `Eq` on a float field, `Ord` without `PartialOrd`, an unwrapped `TryFrom`, using a dropped value, calling `drop` directly, `Copy` with `Drop` | `cargo test -p ch15-compile-fail` |
| `ch15/exercises` | Exercise solutions | `cargo test -p ch15-exercises` |
| `ch15/lab` | Lab 15: Lumen 0.6.0 with the `lumen-vector` crate and `--like FILE`, ranking matches by cosine similarity | `cd ch15/lab && cargo run -- "harbour OR keeper" --like data/storm.txt data/sample.txt data/second.txt data/storm.txt` |

`ch15/lab` is a separate workspace, like `ch11/lab`.

## Chapter 16: Closures

| Folder | What it shows | Run it |
|---|---|---|
| `ch16/capture` | Closure syntax; capturing by reference, by mutable reference and by value; `move`; disjoint fields; closure sizes | `cargo run -p ch16-capture` |
| `ch16/traits` | `Fn`, `FnMut` and `FnOnce` bounds, function pointers, boxed closures, returning closures | `cargo run -p ch16-traits` |
| `ch16/library` | Closures in the standard library: `unwrap_or_else`, `map`, `map_err`, `sort_by_key`, `retain`, `or_insert_with`, patterns | `cargo run -p ch16-library` |
| `ch16/callbacks` | Stored closures: borrowing callbacks with `Box<dyn FnMut + 'a>`, and a cache with a generic closure field | `cargo run -p ch16-callbacks` |
| `ch16/compile-fail` | A capture borrowed twice, an `FnOnce` called twice, mutating in an `Fn`, a consuming closure passed as `Fn`, a missing `move`, two closure types, a reference escaping a closure | `cargo test -p ch16-compile-fail` |
| `ch16/exercises` | Exercise solutions | `cargo test -p ch16-exercises` |
| `ch16/lab` | Lab 16: Lumen 0.7.0 with a ranking pipeline of closures: `--min-words`, `--max-words`, `--in`, `--boost-title`, `--top` | `cd ch16/lab && cargo run -- "gulls OR fog" --boost-title 4 data/sample.txt data/second.txt data/storm.txt` |

`ch16/lab` is a separate workspace, like `ch11/lab`.

## Chapter 17: Iterators

| Folder | What it shows | Run it |
|---|---|---|
| `ch17/basics` | `next`, what a `for` loop does, `iter`/`iter_mut`/`into_iter`, laziness, endless ranges | `cargo run -p ch17-basics` |
| `ch17/adapters` | `map`, `filter`, `enumerate`, `skip`, `take`, `zip`, `chain`, `rev`, `filter_map`, `flat_map`, `take_while`, `skip_while`, `step_by`, `windows`, `peekable` | `cargo run -p ch17-adapters` |
| `ch17/consumers` | `sum`, `count`, `max`, `fold`, `any`, `all`, `find`, `position`, `max_by_key`, `collect` into several types and into `Result`, `partition`, `unzip` | `cargo run -p ch17-consumers` |
| `ch17/custom` | Implementing `Iterator`, `IntoIterator` and `FromIterator`; `iter::from_fn` and `iter::successors` | `cargo run -p ch17-custom` |
| `ch17/benchmarks` | Loops against iterator chains | `cargo bench -p ch17-benchmarks` |
| `ch17/compile-fail` | `collect` without a type, an unused lazy `map`, changing a vector while iterating, using it after `into_iter`, an iterator over a local, references collected as values | `cargo test -p ch17-compile-fail` |
| `ch17/exercises` | Exercise solutions | `cargo test -p ch17-exercises` |
| `ch17/lab` | Lab 17: Lumen 0.8.0 rewritten with iterator pipelines, a lazy tokenizer, and a tokenizer benchmark against the old loops | `cd ch17/lab && cargo bench -p lumen-core --bench search` |

## Chapter 18: Collections

| Folder | What it shows | Run it |
|---|---|---|
| `ch18/vectors` | How a `Vec` grows, `with_capacity`, `remove`/`swap_remove`, `sort_unstable`, `dedup`, `binary_search`, `drain`, and `VecDeque` as a ring buffer | `cargo run -p ch18-vectors` |
| `ch18/maps` | The entry API, `get_disjoint_mut`, keys of your own type, and `BTreeMap` ranges | `cargo run -p ch18-maps` |
| `ch18/sets-heaps` | `HashSet`, `BTreeSet` set operations, `BinaryHeap`, `Reverse`, and the best k of many | `cargo run -p ch18-sets-heaps` |
| `ch18/benchmarks` | Lookups in a `Vec`, a sorted `Vec`, a `HashSet` and a `BTreeSet`; emptying a `Vec` and a `VecDeque` from the front | `cargo bench -p ch18-benchmarks` |
| `ch18/compile-fail` | A key without `Hash`, `f64` in a `BTreeSet`, a reference across `push`, two `get_mut`s, inserting while iterating | `cargo test -p ch18-compile-fail` |
| `ch18/exercises` | Exercise solutions | `cargo test -p ch18-exercises` |
| `ch18/lab` | Lab 18: Lumen 0.9.0 with a heap-based top k, a sorted vocabulary for `--like` and prefix search, and hints for unindexed words | `cd ch18/lab && cargo bench -p lumen-core --bench search` |

## Chapter 19: Strings and Text

| Folder | What it shows | Run it |
|---|---|---|
| `ch19/utf8` | Bytes, `char`s and `char_indices`; slicing on character boundaries; `from_utf8`; raw and byte string literals | `cargo run -p ch19-utf8` |
| `ch19/building` | `push_str`, `write!`, `+`, `join`; case changes that change length; `Cow<str>` | `cargo run -p ch19-building` |
| `ch19/parsing` | `find`, `split`, `split_once`, `strip_prefix`, `parse`, and a settings-file parser | `cargo run -p ch19-parsing` |
| `ch19/formatting` | Width, fill, alignment and precision; display width; `OsStr` and `Path` | `cargo run -p ch19-formatting` |
| `ch19/patterns` | Regular expressions with the `regex` crate: captures, replacement, Unicode classes, errors | `cargo run -p ch19-patterns` |
| `ch19/normalisation` | NFC, NFD and NFKC with `unicode-normalization`; removing accents | `cargo run -p ch19-normalisation` |
| `ch19/compile-fail` | Indexing a string, adding two `&str`s, `push_str` with a `String`, returning a slice of a local, a string as a `char` | `cargo test -p ch19-compile-fail` |
| `ch19/exercises` | Exercise solutions | `cargo test -p ch19-exercises` |
| `ch19/lab` | Lab 19: Lumen 0.10.0 with Unicode word boundaries, case folding and NFC, and a `--matching` regular-expression filter | `cd ch19/lab && cargo test` |

## Chapter 20: Input, Output and the Operating System

| Folder | What it shows | Run it |
|---|---|---|
| `ch20/files` | Whole files, `OpenOptions`, `BufReader`/`BufWriter`, error kinds | `cargo run -p ch20-files` |
| `ch20/folders` | `Path` methods and a sorted recursive folder walk | `cargo run -p ch20-folders` |
| `ch20/streams` | Functions over `BufRead`/`Write`, a counting writer, `read`, `io::copy`, standard error | `cargo run -p ch20-streams` |
| `ch20/serialisation` | serde derives and attributes, JSON and TOML, error messages, `serde_json::Value` | `cargo run -p ch20-serialisation` |
| `ch20/process` | Arguments, environment, exit codes, `Command` with captured output and a stdin pipe | `cargo run -p ch20-process` |
| `ch20/compile-fail` | `?` in a `main` without `Result`, `Write` not in scope, a `Result` used as text, a `&Path` as `&str`, a non-serialisable field | `cargo test -p ch20-compile-fail` |
| `ch20/exercises` | Exercise solutions | `cargo test -p ch20-exercises` |
| `ch20/lab` | Lab 20: Lumen 0.11.0 searches folders, skips non-UTF-8 files in them, and saves and loads its index as JSON | `cd ch20/lab && cargo bench -p lumen-core --bench search` |

## Chapter 21: Smart Pointers and Interior Mutability

| Folder | What it shows | Run it |
|---|---|---|
| `ch21/boxes` | `Box` sizes, a recursive expression tree, moving out of a box, boxed closures | `cargo run -p ch21-boxes` |
| `ch21/shared` | `Rc` counts and drops, `ptr_eq`, `make_mut` clone on write, `Rc<str>` | `cargo run -p ch21-shared` |
| `ch21/cells` | `Cell` and `RefCell` behind `&self`, `try_borrow_mut`, `Rc<RefCell<T>>`, `OnceCell` | `cargo run -p ch21-cells` |
| `ch21/trees` | A folder tree with `Rc` children and `Weak` parents, drop order, a leaking cycle | `cargo run -p ch21-trees` |
| `ch21/arena` | The same tree in a `Vec` linked by index | `cargo run -p ch21-arena` |
| `ch21/benchmarks` | Building and walking 100,000 nodes with `Rc`/`Weak` and with an arena | `cargo bench -p ch21-benchmarks` |
| `ch21/compile-fail` | A recursive type without a `Box`, changing a value in an `Rc`, `Cell::get` on a `String`, a reference out of a `RefCell`, a `Weak` used as a reference | `cargo test -p ch21-compile-fail` |
| `ch21/exercises` | Exercise solutions | `cargo test -p ch21-exercises` |
| `ch21/lab` | Lab 21: Lumen 0.12.0 with a `folders` output format that groups matches into an arena tree of folders | `cd ch21/lab && cargo run -p lumen-cli -- fog library --format folders` |

## Chapter 22: Threads and Shared State

| Folder | What it shows | Run it |
|---|---|---|
| `ch22/spawn` | `spawn` and `join`, `move`, panics in threads, scoped threads borrowing local data | `cargo run -p ch22-spawn` |
| `ch22/sharing` | `Arc`, `Arc<Mutex<T>>` word counts, poisoning, `RwLock` | `cargo run -p ch22-sharing` |
| `ch22/atomics` | `fetch_add` and `fetch_max`, a stop flag with `Release`/`Acquire`, `OnceLock`, `LazyLock` | `cargo run -p ch22-atomics` |
| `ch22/channels` | `mpsc` producers, a bounded `sync_channel`, a pipeline, closed channels | `cargo run -p ch22-channels` |
| `ch22/parallel` | rayon: `par_iter`, ordered `collect`, `fold`/`reduce`, `join`, `par_sort_unstable` | `cargo run -p ch22-parallel` |
| `ch22/benchmarks` | Counting primes on one thread, on scoped threads with equal ranges, and with rayon | `cargo bench -p ch22-benchmarks` |
| `ch22/compile-fail` | Borrowing into `spawn`, two threads changing one counter, an `Rc` sent to a thread, an `Arc<RefCell>` shared, a `Mutex` used without `lock` | `cargo test -p ch22-compile-fail` |
| `ch22/exercises` | Exercise solutions | `cargo test -p ch22-exercises` |
| `ch22/lab` | Lab 22: Lumen 0.13.0 reads and tokenizes files on several threads (`--jobs`), building exactly the same index | `cd ch22/lab && cargo bench -p lumen-core --bench search -- "index 200"` |

## Chapter 23: Asynchronous Programming

| Folder | What it shows | Run it |
|---|---|---|
| `ch23/basics` | `async fn`, `.await`, `join!`, `tokio::spawn`, ten thousand tasks | `cargo run -p ch23-basics` |
| `ch23/machinery` | A hand-written `Future`, a ten-line `block_on` executor, a future woken by another thread | `cargo run -p ch23-machinery` |
| `ch23/files` | `tokio::fs`, `JoinSet`, async lines and writes, `spawn_blocking` | `cargo run -p ch23-files` |
| `ch23/coordination` | `timeout`, `select!` and cancellation, an actor with `mpsc` and `oneshot`, a `Semaphore` | `cargo run -p ch23-coordination` |
| `ch23/compile-fail` | A future used without `.await`, `.await` outside async code, an `Rc` or `MutexGuard` held across `.await` in a spawned task, a recursive `async fn` | `cargo test -p ch23-compile-fail` |
| `ch23/exercises` | Exercise solutions | `cargo test -p ch23-exercises` |
| `ch23/lab` | Lab 23: Lumen 0.14.0 adds `lumen-serve`, which answers queries over TCP, a task per connection, with graceful shutdown | `cd ch23/lab && cargo run -p lumen-server -- data library` |

## Chapter 24: Building a Networked Service

| Folder | What it shows | Run it |
|---|---|---|
| `ch24/http` | An HTTP server and client written by hand over tokio's TCP, to show what HTTP is | `cargo run -p ch24-http` |
| `ch24/api` | A JSON API with axum: routes, `State`, `Path`, `Query` and `Json` extractors, an error type, requests sent in-process with `oneshot` | `cargo run -p ch24-api` |
| `ch24/served` | Serving with `axum::serve`, `tracing` logs, a `from_fn` middleware, graceful shutdown, a reqwest client | `cargo run -p ch24-served` |
| `ch24/compile-fail` | Handlers axum rejects: the body extractor not last (with and without `debug_handler`), a query type that isn't `Deserialize`, a return type that isn't a response, an `Rc` held across `.await` | `cargo test -p ch24-compile-fail` |
| `ch24/exercises` | Exercise solutions | `cargo test -p ch24-exercises` |
| `ch24/lab` | Lab 24: Lumen 0.15.0's `lumen-serve` speaks HTTP by default: `/search`, `/documents/{id}` and `/health` as JSON, request logs, graceful shutdown; `--protocol lines` keeps Lab 23's protocol | `cd ch24/lab && cargo run -p lumen-server -- data library` |

## Chapter 25: Macros

| Folder | What it shows | Run it |
|---|---|---|
| `ch25/declarative` | `macro_rules!`: rules, fragments, repetition, recursion, macros that declare structs and enums | `cargo run -p ch25-declarative` |
| `ch25/hygiene` | Hygiene, names passed in, `stringify!`, an exported macro using `$crate`, `line!` and `file!` | `cargo run -p ch25-hygiene` |
| `ch25/describe` | Procedural macros with `syn` and `quote`: `#[derive(Describe)]` with a helper attribute, `#[logged]`, `hex!` | (a macro crate, used by `ch25/procedural`) |
| `ch25/procedural` | Using the three procedural macros | `cargo run -p ch25-procedural` |
| `ch25/compile-fail` | A call no rule matches, a variable hidden by hygiene, endless recursion, and errors reported by procedural macros | `cargo test -p ch25-compile-fail` |
| `ch25/exercises` | Exercise solutions (Exercise 6's derive is in `ch25/exercises-derive`) | `cargo test -p ch25-exercises` |
| `ch25/lab` | Lab 25: Lumen 0.16.0 adds `lumen-derive`, whose `#[derive(Record)]` writes `Hit` as table rows for the csv and new tsv formats, with trybuild tests of its errors | `cd ch25/lab && cargo run -p lumen-cli -- "fog AND harbour" data library --format tsv` |

## Chapter 26: Unsafe Rust

| Folder | What it shows | Run it |
|---|---|---|
| `ch26/pointers` | Raw pointers: `&raw const`/`&raw mut`, null, `add`, `ptr::swap`, a hand-written `split_at_mut` | `cargo run -p ch26-pointers` |
| `ch26/superpowers` | `unsafe fn` with `# Safety`, `static mut` beside an atomic, `unsafe impl Send`, a union | `cargo run -p ch26-superpowers` |
| `ch26/uninit` | `MaybeUninit`, and `StackVec`, a safe fixed-capacity vector over it | `cargo run -p ch26-uninit`; `cargo +nightly miri test -p ch26-uninit --lib` |
| `ch26/miri` | Two bugs ordinary tests miss (use after free, two `&mut`), ignored unless run under Miri | `cargo +nightly miri test -p ch26-miri -- --ignored` |
| `ch26/compile-fail` | A raw pointer read or `unsafe fn` call outside `unsafe`, a reference to a `static mut`, a raw pointer sent to a thread, a union read, `unsafe impl` of a safe trait | `cargo test -p ch26-compile-fail` |
| `ch26/exercises` | Exercise solutions (they pass under Miri too) | `cargo test -p ch26-exercises` |
| `ch26/lab` | Lab 26: Lumen 0.17.0 adds `StrArena`, a string arena with a safe API checked by Miri, an interner, and `lumen --words N` | `cd ch26/lab && cargo run -p lumen-cli -- "fog AND harbour" data library --words 5` |

## Chapter 27: Foreign Functions and Interoperability

| Folder | What it shows | Run it |
|---|---|---|
| `ch27/c-from-rust` | Calling C: a build script with `cc`, `unsafe extern "C"` with `safe fn`, a `#[repr(C)]` struct, `CString`/`CStr`, a callback, safe wrappers | `cargo run -p ch27-c-from-rust` |
| `ch27/export` | A Rust library with a C interface: an opaque `Tally` handle, `#[unsafe(no_mangle)]`, strings Rust frees, a cbindgen header checked by a test | `cargo test -p ch27-export` (`UPDATE_HEADER=1` rewrites `include/tally.h`) |
| `ch27/c-host` | C code using the Rust library through `tally.h` | `cargo run -p ch27-c-host` |
| `ch27/compile-fail` | A non-`unsafe` extern block, a foreign call outside `unsafe`, `#[no_mangle]` without `unsafe`, a `String` and a `&str` passed to C | `cargo test -p ch27-compile-fail` |
| `ch27/exercises` | Exercise solutions (`strlen`, `qsort`, a C min/max, exported functions and a handle) | `cargo test -p ch27-exercises` |
| `ch27/lab` | Lab 27: Lumen 0.18.0 adds `lumen-py`, a Python package built with PyO3 and maturin, tested with pytest | `cd ch27/lab/lumen-py && maturin develop && pytest tests` (in a virtual environment) |

## Chapter 28: Performance

| Folder | What it shows | Run it |
|---|---|---|
| `ch28/allocations` | A counting global allocator, and fewer allocations by reserving, appending, borrowing, `Cow` and reusing a buffer | `cargo run -p ch28-allocations` |
| `ch28/layout` | Padding and field order (`offset_of!`), niches, enum sizes, arrays of structs and structs of arrays | `cargo run -p ch28-layout` |
| `ch28/speed` | Memory order, rows against columns, bounds checks and SIMD, with criterion benchmarks | `cargo bench -p ch28-speed` |
| `ch28/compile-fail` | `GlobalAlloc` without `unsafe impl`, two global allocators, a vector moved in a loop | `cargo test -p ch28-compile-fail` |
| `ch28/exercises` | Exercise solutions, with allocation counts checked by a per-thread counting allocator | `cargo test -p ch28-exercises` |
| `ch28/lab` | Lab 28: Lumen 0.19.0 tokenizes in linear time, allocates per term instead of per word, uses FxHash, and records each change in `PERFORMANCE.md` | `cd ch28/lab && cargo bench -p lumen-core` |

## Chapter 29: Numerical Computing and Data

| Folder | What it shows | Run it |
|---|---|---|
| `ch29/arrays` | ndarray: making arrays, views and slices, arithmetic with broadcasting, reductions along an axis, `Zip`, matrix products, a slice viewed as an array | `cargo run -p ch29-arrays` |
| `ch29/precision` | Floating-point rounding, sums that drift (Kahan), cancellation in variance (two passes, Welford), tolerances, rounding modes, NaN and `total_cmp` | `cargo run -p ch29-precision` |
| `ch29/linalg` | Gaussian elimination with partial pivoting, least squares by the normal equations, and digits lost to badly scaled data | `cargo run -p ch29-linalg` |
| `ch29/frames` | Polars: a messy CSV cleaned by a lazy query, grouped, joined with another table, and saved as Parquet | `cargo run -p ch29-frames` |
| `ch29/compile-fail` | An `Array2` built from one dimension, a float array times an integer array, an array moved by `+` | `cargo test -p ch29-compile-fail` |
| `ch29/exercises` | Exercise solutions (column statistics, standardising, a running variance, moving averages, a cosine matrix, power iteration) | `cargo test -p ch29-exercises` |
| `ch29/lab` | Lab 29: Lumen 0.20.0 adds `lumen-stats`, a Polars table of documents, a folder summary and the most similar pairs by one ndarray matrix product, written by `lumen --stats FILE` | `cd ch29/lab && cargo run -p lumen-cli -- fog library --stats stats.csv` |

## Chapter 30: Machine Learning in Rust

| Folder | What it shows | Run it |
|---|---|---|
| `ch30/linear` | linfa: a linear regression on seeded data, a shuffled train/test split, mean absolute error and R² | `cargo run -p ch30-linear` |
| `ch30/clusters` | linfa: k-means clustering, inertia for k = 1 to 5, centroids and new points assigned | `cargo run -p ch30-clusters` |
| `ch30/classify` | linfa: logistic regression, a confusion matrix, accuracy, precision, recall, F1 and probabilities | `cargo run -p ch30-classify` |
| `ch30/tensors` | Burn 0.22 on the flex CPU backend: tensors, automatic differentiation and gradient descent | `cargo run -p ch30-tensors` |
| `ch30/network` | Burn: a two-layer network learns a circular boundary, then is saved to a burnpack file and loaded | `cargo run -p ch30-network` |
| `ch30/compile-fail` | `fit` without linfa's `Fit` trait, a tensor of the wrong rank, an integer tensor where floats are needed | `cargo test -p ch30-compile-fail` |
| `ch30/exercises` | Exercise solutions (accuracy, a confusion matrix, a seeded split, k folds, gradient descent and k-means by hand) | `cargo test -p ch30-exercises` |
| `ch30/lab` | Lab 30: Lumen 0.21.0 adds `lumen-classify`, multinomial naive Bayes trained on `topics/`, cross-validated, saved as JSON, used by `lumen --classify` | `cd ch30/lab && cargo run -p lumen-cli -- fog library --classify topics` |

## Chapter 31: Running Language Models Locally

| Folder | What it shows | Run it |
|---|---|---|
| `ch31/attention` | Candle: scaled dot-product attention on four tokens, with and without a causal mask | `cargo run -p ch31-attention` |
| `ch31/sampling` | Temperature, and argmax, top-k and top-p sampling with candle-transformers' `LogitsProcessor` (seeded) | `cargo run -p ch31-sampling` |
| `ch31/tokenize` | Training a small BPE tokenizer with `tokenizers`, then encoding and decoding | `cargo run -p ch31-tokenize` |
| `ch31/gguf` | Reading a GGUF model file's settings and tensor directory without loading its weights | `cargo run --release -p ch31-gguf -- MODEL.gguf` |
| `ch31/generate` | Qwen2.5-0.5B-Instruct (GGUF, quantised) on the CPU: chat prompt, key-value cache, streaming, tokens per second. **Downloads about 500 MB on first run** | `cargo run --release -p ch31-generate` |
| `ch31/embed` | all-MiniLM-L6-v2 sentence embeddings with Candle's BERT: mean pooling and a cosine similarity matrix. **Downloads about 90 MB on first run** | `cargo run --release -p ch31-embed` |
| `ch31/compile-fail` | `?` from a `Send + Sync` boxed error into `Box<dyn Error>`, an encoding used without handling its `Result`, `forward` through a `&` reference | `cargo test -p ch31-compile-fail` |
| `ch31/exercises` | Exercise solutions (softmax with temperature, top-p, mean pooling, attention, nearest vectors, key-value cache size) | `cargo test -p ch31-exercises` |
| `ch31/lab` | Lab 31: Lumen 0.22.0 adds `lumen-embed`, an `Embedder` trait with a hashing embedder and MiniLM behind the `minilm` feature, and `lumen --meaning` | `cd ch31/lab && cargo run -p lumen-cli -- "ships OR mill" library --meaning "vessels sailing past in the dark"` |

## Chapter 32: Building AI Applications

| Folder | What it shows | Run it |
|---|---|---|
| `ch32/llm` | `ch32-llm`: a small chat-completions client on reqwest and serde (timeouts, retries, hidden key, streaming, tools, JSON Schema output) and, behind the `fake` feature, a fake server for tests | `cargo test -p ch32-llm` |
| `ch32/ask` | One question to a model, with token counts. **Needs a model server** (`LLM_MODEL`, `LLM_BASE_URL`) | `LLM_MODEL=qwen3.5:2b cargo run -p ch32-ask -- "Why do lighthouses flash in different patterns?"` |
| `ch32/stream` | A reply streamed as server-sent events, with time to the first piece. **Needs a model server** | `LLM_MODEL=qwen3.5:2b cargo run -p ch32-stream` |
| `ch32/extract` | Structured output against a JSON Schema, checked with serde and retried once with the error. **Needs a model server** | `LLM_MODEL=qwen3.5:2b cargo run -p ch32-extract` |
| `ch32/tools` | A bounded tool-calling loop with `search` and `read` over a small library. **Needs a model server** | `LLM_MODEL=qwen3.5:2b cargo run -p ch32-tools` |
| `ch32/guard` | Prompt injection: outside text marked as data, and an action tool that runs only after a person approves. **Needs a model server** | `LLM_MODEL=qwen3.5:2b cargo run -p ch32-guard` |
| `ch32/evaluate` | A small evaluation: five cases, three runs each, with a score. **Needs a model server** | `LLM_MODEL=qwen3.5:2b cargo run -p ch32-evaluate` |
| `ch32/compile-fail` | text used as if every reply had some (`content` is an `Option`), tool arguments without `Deserialize`, a `String` tool name matched against `&str` literals | `cargo test -p ch32-compile-fail` |
| `ch32/exercises` | Exercise solutions (request cost, JSON inside a reply, citations, backoff, fitting the history, redaction) | `cargo test -p ch32-exercises` |
| `ch32/lab` | Lab 32: Lumen 0.23.0 adds `lumen-llm` and `lumen-ask`, and `lumen --answer`, which answers from the closest passages and checks the answer's citations. **Needs a model server** | `cd ch32/lab && LLM_MODEL=qwen3.5:2b cargo run -p lumen-cli -- "fog OR keeper" library --answer "When does the keeper light the lamp?"` |

## Chapter 33: Capstone: Shipping a Rust AI Tool

| Folder | What it shows | Run it |
|---|---|---|
| `ch33/config` | Layered settings (defaults, a TOML file, environment, flags) that remember where each value came from, and a `Secret` type that can't be printed | `cd ch33/config && cargo run -p ch33-config -- lumen.toml` |
| `ch33/api` | A library written for publishing: documented with `#![warn(missing_docs)]`, examples that run as doc tests, `#[non_exhaustive]` types | `cargo test -p ch33-api` |
| `ch33/nostd` | A `#![no_std]` library (FNV-1a hash, a fixed-size buffer with a const generic) tested on the host | `cargo test -p ch33-nostd` |
| `ch33/compile-fail` | Printing a `Secret`, matching a `#[non_exhaustive]` enum and building a `#[non_exhaustive]` struct from another crate | `cargo test -p ch33-compile-fail` |
| `ch33/exercises` | Exercise solutions (next version, human-readable sizes, archive names, checksum files, layered settings, release notes from a changelog) | `cargo test -p ch33-exercises` |
| `ch33/lab` | Lab 33: Lumen 1.0.0, with statistics as a default `stats` feature, `lumen.toml`, a long `--version`, a `dist` profile, README, changelog and a tag-triggered release workflow with checksummed archives | `cd ch33/lab && cargo run -p lumen-cli -- --version` |

`ch17/lab` to `ch33/lab` are separate workspaces, like `ch11/lab`. `ch27/lab/lumen-py` to `ch33/lab/lumen-py` are workspaces of their own too, built by maturin, so the lab's `cargo test` doesn't need Python.

`ch31/generate`, `ch31/embed` and Lab 31's `minilm` feature download open-weight models from the Hugging Face Hub into its usual cache the first time they run (the models are under the Apache 2.0 licence). Nothing downloads during `cargo build` or `cargo test`, and CI runs neither program: it only lints the `minilm` feature.

The `ch32` programs and Lab 32's `--answer` talk to any server that speaks the chat-completions protocol: a local one such as Ollama (the default address, `http://localhost:11434/v1`) or a hosted service, set with `LLM_BASE_URL`, `LLM_MODEL` and, if the service needs one, `LLM_API_KEY`. With Ollama's Qwen 3.5 models, set `LLM_REASONING_EFFORT=none` for quick answers. Their tests never need a model or a network: they run against `ch32-llm`'s fake server.

## Licence

The code is MIT licensed (see `LICENSE`). The book's text is not part of this repository.
