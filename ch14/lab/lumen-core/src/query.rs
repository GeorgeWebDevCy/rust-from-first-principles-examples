//! A small query language: words, `AND`, `OR`, `NOT` and parentheses.
//!
//! Two words side by side mean `AND`. `NOT` binds most tightly, then `AND`, then `OR`.
use thiserror::Error;

use std::collections::HashMap;

use crate::index::{DocId, Index};
use crate::score::Scorer;
use crate::tokens::Tokenizer;

/// A parsed query: a tree whose leaves are words.
#[derive(Debug, Clone, PartialEq)]
pub enum Query {
    Term(String),
    Not(Box<Query>),
    And(Box<Query>, Box<Query>),
    Or(Box<Query>, Box<Query>),
}

/// Why a query could not be parsed.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum ParseError {
    #[error("the query is empty")]
    Empty,
    #[error("the query ends too early")]
    UnexpectedEnd,
    #[error("did not expect {0:?} here")]
    Unexpected(String),
    #[error("a '(' is never closed")]
    UnclosedParen,
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Word(String),
    And,
    Or,
    Not,
    Open,
    Close,
}

impl Token {
    fn text(&self) -> String {
        match self {
            Token::Word(word) => word.clone(),
            Token::And => String::from("AND"),
            Token::Or => String::from("OR"),
            Token::Not => String::from("NOT"),
            Token::Open => String::from("("),
            Token::Close => String::from(")"),
        }
    }
}

fn lex(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    for piece in input
        .replace('(', " ( ")
        .replace(')', " ) ")
        .split_whitespace()
    {
        let token = match piece {
            "AND" => Token::And,
            "OR" => Token::Or,
            "NOT" => Token::Not,
            "(" => Token::Open,
            ")" => Token::Close,
            word => Token::Word(word.to_lowercase()),
        };
        tokens.push(token);
    }
    tokens
}

/// A recursive-descent parser: one method per level of precedence.
struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.position).cloned();
        self.position += 1;
        token
    }

    // or := and ("OR" and)*
    fn or(&mut self) -> Result<Query, ParseError> {
        let mut left = self.and()?;
        while let Some(Token::Or) = self.peek() {
            self.next();
            let right = self.and()?;
            left = Query::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    // and := not ("AND"? not)*
    fn and(&mut self) -> Result<Query, ParseError> {
        let mut left = self.not()?;
        loop {
            match self.peek() {
                Some(Token::And) => {
                    self.next();
                }
                Some(Token::Word(_) | Token::Not | Token::Open) => {}
                _ => return Ok(left),
            }
            let right = self.not()?;
            left = Query::And(Box::new(left), Box::new(right));
        }
    }

    // not := "NOT" not | word | "(" or ")"
    fn not(&mut self) -> Result<Query, ParseError> {
        match self.next() {
            Some(Token::Not) => Ok(Query::Not(Box::new(self.not()?))),
            Some(Token::Word(word)) => Ok(Query::Term(word)),
            Some(Token::Open) => {
                let inner = self.or()?;
                match self.next() {
                    Some(Token::Close) => Ok(inner),
                    _ => Err(ParseError::UnclosedParen),
                }
            }
            Some(other) => Err(ParseError::Unexpected(other.text())),
            None => Err(ParseError::UnexpectedEnd),
        }
    }
}

impl Query {
    /// Parses a query such as `fog AND NOT (ships OR gulls)`.
    ///
    /// ```
    /// use lumen_core::Query;
    ///
    /// let query = Query::parse("fog NOT (ships OR gulls)").unwrap();
    /// assert_eq!(query.to_text(), "(fog AND NOT (ships OR gulls))");
    /// assert!(Query::parse("fog AND").is_err());
    /// ```
    pub fn parse(input: &str) -> Result<Query, ParseError> {
        let tokens = lex(input);
        if tokens.is_empty() {
            return Err(ParseError::Empty);
        }
        let mut parser = Parser {
            tokens,
            position: 0,
        };
        let query = parser.or()?;
        match parser.next() {
            None => Ok(query),
            Some(token) => Err(ParseError::Unexpected(token.text())),
        }
    }

    /// The query written out with every group in parentheses.
    pub fn to_text(&self) -> String {
        match self {
            Query::Term(word) => word.clone(),
            Query::Not(inner) => format!("NOT {}", inner.to_text()),
            Query::And(left, right) => format!("({} AND {})", left.to_text(), right.to_text()),
            Query::Or(left, right) => format!("({} OR {})", left.to_text(), right.to_text()),
        }
    }

    /// For each document in the index, whether it matches.
    pub fn matches<T: Tokenizer>(&self, index: &Index<T>) -> Vec<bool> {
        match self {
            Query::Term(word) => {
                let mut found = vec![false; index.len()];
                for (document, _) in index.search(word) {
                    found[document.id().0] = true;
                }
                found
            }
            Query::Not(inner) => inner.matches(index).iter().map(|m| !m).collect(),
            Query::And(left, right) => {
                combine(left.matches(index), right.matches(index), |a, b| a && b)
            }
            Query::Or(left, right) => {
                combine(left.matches(index), right.matches(index), |a, b| a || b)
            }
        }
    }

    /// The ids of the matching documents, in the order they were added.
    pub fn run<T: Tokenizer>(&self, index: &Index<T>) -> Vec<DocId> {
        let mut ids = Vec::new();
        for (i, matched) in self.matches(index).into_iter().enumerate() {
            if matched {
                ids.push(DocId(i));
            }
        }
        ids
    }
}

impl Query {
    /// The words the query looks for, leaving out those under a `NOT`.
    pub fn terms(&self) -> Vec<&str> {
        let mut terms = Vec::new();
        self.collect_terms(&mut terms);
        terms
    }

    fn collect_terms<'q>(&'q self, terms: &mut Vec<&'q str>) {
        match self {
            Query::Term(word) => terms.push(word),
            Query::Not(_) => {}
            Query::And(left, right) | Query::Or(left, right) => {
                left.collect_terms(terms);
                right.collect_terms(terms);
            }
        }
    }

    /// The matching documents, each scored by adding up `scorer`'s scores for the
    /// query's terms, best first. Documents with equal scores keep the order in
    /// which they were added.
    pub fn ranked<T: Tokenizer, S: Scorer + ?Sized>(
        &self,
        index: &Index<T>,
        scorer: &S,
    ) -> Vec<(DocId, f64)> {
        let mut scores: HashMap<DocId, f64> = HashMap::new();
        for term in self.terms() {
            for (document, score) in index.rank(term, scorer) {
                *scores.entry(document.id()).or_insert(0.0) += score;
            }
        }
        let mut ranked = Vec::new();
        for id in self.run(index) {
            ranked.push((id, scores.get(&id).copied().unwrap_or(0.0)));
        }
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        ranked
    }
}

fn combine(left: Vec<bool>, right: Vec<bool>, op: fn(bool, bool) -> bool) -> Vec<bool> {
    let mut out = Vec::with_capacity(left.len());
    for (a, b) in left.into_iter().zip(right) {
        out.push(op(a, b));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn term(word: &str) -> Box<Query> {
        Box::new(Query::Term(word.to_string()))
    }

    #[test]
    fn precedence_is_not_then_and_then_or() {
        let query = Query::parse("a OR b c AND NOT d").unwrap();
        assert_eq!(query.to_text(), "(a OR ((b AND c) AND NOT d))");
        assert_eq!(
            Query::parse("NOT a b").unwrap(),
            Query::And(Box::new(Query::Not(term("a"))), term("b"))
        );
    }

    #[test]
    fn parentheses_group_and_words_are_lower_cased() {
        let query = Query::parse("(Fog OR gulls) ships").unwrap();
        assert_eq!(query.to_text(), "((fog OR gulls) AND ships)");
    }

    #[test]
    fn errors_say_what_went_wrong() {
        assert_eq!(Query::parse("   "), Err(ParseError::Empty));
        assert_eq!(Query::parse("fog AND"), Err(ParseError::UnexpectedEnd));
        assert_eq!(Query::parse("(fog"), Err(ParseError::UnclosedParen));
        assert_eq!(
            Query::parse("fog )"),
            Err(ParseError::Unexpected(String::from(")")))
        );
        assert_eq!(
            Query::parse("OR fog"),
            Err(ParseError::Unexpected(String::from("OR")))
        );
    }

    #[test]
    fn evaluation_follows_the_tree() {
        let mut index = Index::new();
        index.add("a", String::from("fog and ships"));
        index.add("b", String::from("fog alone"));
        index.add("c", String::from("ships alone"));
        let run = |text: &str| Query::parse(text).unwrap().run(&index);
        assert_eq!(run("fog"), vec![DocId(0), DocId(1)]);
        assert_eq!(run("fog NOT ships"), vec![DocId(1)]);
        assert_eq!(run("fog OR ships"), vec![DocId(0), DocId(1), DocId(2)]);
        assert_eq!(run("NOT (fog OR ships)"), vec![]);
        assert_eq!(run("whale"), vec![]);
    }

    #[test]
    fn terms_leave_out_negated_words() {
        let query = Query::parse("fog (ships OR gulls) NOT keeper").unwrap();
        assert_eq!(query.terms(), ["fog", "ships", "gulls"]);
    }

    #[test]
    fn ranked_adds_up_the_scores_of_the_terms() {
        let mut index = Index::new();
        index.add("a.txt", String::from("fog fog ships"));
        index.add("b.txt", String::from("fog ships ships ships"));
        index.add("c.txt", String::from("gulls"));
        let query = Query::parse("fog OR ships").unwrap();
        assert_eq!(
            query.ranked(&index, &crate::score::Count),
            [(DocId(1), 4.0), (DocId(0), 3.0)]
        );
    }
}
