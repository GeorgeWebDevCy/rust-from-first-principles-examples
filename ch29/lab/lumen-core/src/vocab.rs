//! Counting words with an interner: each distinct word is stored once, in a
//! [`StrArena`], and counted by a small number, its [`Symbol`].
use std::collections::HashMap;

use crate::arena::StrArena;
use crate::index::Document;
use crate::tokens::Tokenizer;

/// A number standing for one distinct string in an [`Interner`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Symbol(u32);

/// Gives each distinct string a [`Symbol`], storing the string once in an arena.
pub struct Interner<'a> {
    arena: &'a StrArena,
    symbols: HashMap<&'a str, Symbol>,
    strings: Vec<&'a str>,
}

impl<'a> Interner<'a> {
    pub fn new(arena: &'a StrArena) -> Interner<'a> {
        Interner {
            arena,
            symbols: HashMap::new(),
            strings: Vec::new(),
        }
    }

    /// The symbol for `text`, storing `text` in the arena the first time it's seen.
    pub fn intern(&mut self, text: &str) -> Symbol {
        if let Some(&symbol) = self.symbols.get(text) {
            return symbol;
        }
        let symbol = Symbol(u32::try_from(self.strings.len()).expect("fewer than 2^32 strings"));
        let stored = self.arena.alloc(text);
        self.symbols.insert(stored, symbol);
        self.strings.push(stored);
        symbol
    }

    /// The string `symbol` stands for.
    pub fn resolve(&self, symbol: Symbol) -> &'a str {
        self.strings[symbol.0 as usize]
    }

    /// How many distinct strings have been interned.
    pub fn len(&self) -> usize {
        self.strings.len()
    }

    pub fn is_empty(&self) -> bool {
        self.strings.is_empty()
    }
}

/// The `n` most common terms in `documents`, most common first, with their counts.
/// Ties are broken alphabetically. The terms are stored in `arena`.
pub fn common_words<'a>(
    documents: &[&Document],
    tokenizer: &impl Tokenizer,
    arena: &'a StrArena,
    n: usize,
) -> Vec<(&'a str, usize)> {
    let mut interner = Interner::new(arena);
    let mut counts: HashMap<Symbol, usize> = HashMap::new();
    for document in documents {
        for token in tokenizer.tokenize(document.text()) {
            let term = tokenizer.normalise(token.text);
            *counts.entry(interner.intern(&term)).or_insert(0) += 1;
        }
    }
    let mut words: Vec<(&'a str, usize)> = counts
        .into_iter()
        .map(|(symbol, count)| (interner.resolve(symbol), count))
        .collect();
    words.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    words.truncate(n);
    words
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Index, Words};

    #[test]
    fn the_same_text_gets_the_same_symbol() {
        let arena = StrArena::new();
        let mut interner = Interner::new(&arena);
        let fog = interner.intern("fog");
        let harbour = interner.intern("harbour");
        assert_eq!(interner.intern("fog"), fog);
        assert_ne!(fog, harbour);
        assert_eq!(interner.resolve(harbour), "harbour");
        assert_eq!(interner.len(), 2);
        assert_eq!(arena.bytes(), 10, "each string is stored once");
    }

    #[test]
    fn common_words_are_counted_across_documents() {
        let mut index = Index::new();
        index.add("a.txt", String::from("Fog over the harbour. Fog again."));
        index.add("b.txt", String::from("The ships leave the harbour."));
        let documents: Vec<&Document> = (0..2)
            .map(|i| index.document(crate::DocId(i)).unwrap())
            .collect();
        let arena = StrArena::new();
        let words = common_words(&documents, &Words, &arena, 3);
        assert_eq!(words, [("the", 3), ("fog", 2), ("harbour", 2)]);
    }
}
