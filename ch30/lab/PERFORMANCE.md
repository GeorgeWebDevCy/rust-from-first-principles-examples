# Lumen performance notes

Measured with `cargo bench -p lumen-core` (criterion, `lumen-core/benches/search.rs`)
on the machine used for the book: 200 generated documents of 500 words, each one long
line. Times are criterion's middle estimate. Rerun on your own machine before comparing.

| Benchmark                        | Before   | 1. Columns | 2. Cow   | 3. FxHash |
|----------------------------------|----------|------------|----------|-----------|
| tokenize 200 documents           | 7.33 ms  | 1.85 ms    | 1.81 ms  | 1.81 ms   |
| tokenize 2,000 words on one line | 385 µs   | 35.5 µs    |          |           |
| index 200 documents              | 18.45 ms | 13.26 ms   | 12.21 ms | 9.22 ms   |
| rank the matches like a document | 6.48 ms  |            | 3.33 ms  | 2.27 ms   |

Allocations analysing 2,000 words of 100 terms (`tests/allocations.rs`): 2,017 before
change 2, 117 after.

## 1. Count columns from the last token (kept)

Each token counted the characters from the start of its line to find its column, so
a line of n words took time in proportion to n². The tokenizer now counts from the
previous token. The same 2,000 words took 8 times as long on one line as on 40 lines;
now they take the same time. Indexing: 18.45 ms to 13.26 ms.

## 2. `normalise` returns `Cow<str>`; count terms without `entry` (kept)

Words already in their indexed form are borrowed, not copied, and a term is turned
into a `String` only the first time a document uses it. Allocations per document fell
from one per word to one per term. Ranking like a document halved. This changes the
`Tokenizer` trait's signature: a breaking change for anyone implementing it.

## 3. FxHash for the term maps (kept)

`rustc-hash`'s `FxBuildHasher` instead of SipHash. Two 10-second runs each, in one
session: FxHash 9.22 and 9.36 ms, SipHash 12.83 and 13.09 ms. (A first, short run
said 14.0 ms, slower; the machine was busy.) FxHash doesn't resist hash flooding,
which doesn't matter for indexing the user's own files.

## 4. `lto = "fat"` and `codegen-units = 1` (not kept)

Two 10-second runs with and two without, in one session:

| Benchmark                        | Without          | With             |
|----------------------------------|------------------|------------------|
| index 200 documents              | 9.99, 8.91 ms    | 13.34, 9.38 ms   |
| rank the matches like a document | 2.27, 2.29 ms    | 2.88, 2.70 ms    |

No improvement, and ranking was slower every time, so the release profile keeps only
`debug = "line-tables-only"`, for profilers.
