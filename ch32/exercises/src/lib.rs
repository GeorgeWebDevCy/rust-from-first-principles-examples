//! Chapter 32 exercises: worked answers, checked by the tests at the bottom.
//! None of them needs a model or a network.
use std::time::Duration;

/// Exercise 1 (★): the cost of a request, given prices per million tokens,
/// which is how services usually quote them. Input and output are priced
/// separately; output usually costs more.
pub fn cost(
    prompt_tokens: u32,
    completion_tokens: u32,
    per_million_in: f64,
    per_million_out: f64,
) -> f64 {
    (f64::from(prompt_tokens) * per_million_in + f64::from(completion_tokens) * per_million_out)
        / 1_000_000.0
}

/// Exercise 2 (★★): the first complete JSON object in a model's reply, which
/// may wrap it in prose or a code fence. Braces inside strings don't count,
/// and nor do escaped quotes. `None` if no object is complete.
pub fn extract_json(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let mut depth = 0;
    let mut in_string = false;
    let mut escaped = false;
    for (offset, c) in text[start..].char_indices() {
        if in_string {
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[start..start + offset + 1]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Why an answer's citations can't be trusted.
#[derive(Debug, PartialEq)]
pub enum CitationError {
    /// The answer cites nothing.
    None,
    /// The answer cites a source that wasn't given.
    Unknown(usize),
}

/// Exercise 3 (★★): the sources an answer cites as `[1]`, `[2]`..., in order
/// of first appearance, checked against the number of sources given.
pub fn citations(answer: &str, sources: usize) -> Result<Vec<usize>, CitationError> {
    let mut cited = Vec::new();
    for (i, _) in answer.match_indices('[') {
        let rest = &answer[i + 1..];
        let Some(end) = rest.find(']') else { break };
        // "[note]" or "[ 1 ]" aren't citations; only digits between brackets are.
        let Ok(n) = rest[..end].parse::<usize>() else {
            continue;
        };
        if n == 0 || n > sources {
            return Err(CitationError::Unknown(n));
        }
        if !cited.contains(&n) {
            cited.push(n);
        }
    }
    if cited.is_empty() {
        Err(CitationError::None)
    } else {
        Ok(cited)
    }
}

/// Exercise 4 (★★): how long to wait before retry number `attempt` (0 for the
/// first retry): `base` doubled each time, but never more than `cap`, and
/// never overflowing however large `attempt` is.
pub fn backoff(attempt: u32, base: Duration, cap: Duration) -> Duration {
    let factor = 1u32.checked_shl(attempt).unwrap_or(u32::MAX);
    base.checked_mul(factor).unwrap_or(cap).min(cap)
}

/// Exercise 5 (★★): the messages to send when a conversation is longer than
/// the model's limit: the first (the system message) always, then as many of
/// the most recent as fit in `budget` tokens, in their original order.
/// `count` estimates a message's tokens.
pub fn fit_history<'a>(
    messages: &[&'a str],
    budget: usize,
    count: impl Fn(&str) -> usize,
) -> Vec<&'a str> {
    let Some((&system, rest)) = messages.split_first() else {
        return Vec::new();
    };
    let mut left = budget.saturating_sub(count(system));
    let mut kept = Vec::new();
    for &message in rest.iter().rev() {
        let size = count(message);
        if size > left {
            break;
        }
        left -= size;
        kept.push(message);
    }
    kept.push(system);
    kept.reverse();
    kept
}

/// Exercise 6 (★★★): the text with email addresses replaced by `[EMAIL]` and
/// runs of 8 or more digits (spaces and dashes between them allowed, as in
/// card and account numbers) replaced by `[NUMBER]`, before it's sent to a
/// service. Shorter numbers, such as times and years, are kept.
pub fn redact(text: &str) -> String {
    let mut out = String::new();
    for word in text.split_inclusive(' ') {
        let trimmed = word.trim_end_matches([' ', '.', ',', ';', ':', ')', '!', '?']);
        let (core, tail) = word.split_at(trimmed.len());
        if is_email(core) {
            out.push_str("[EMAIL]");
            out.push_str(tail);
        } else {
            out.push_str(word);
        }
    }
    redact_numbers(&out)
}

fn is_email(word: &str) -> bool {
    let Some((local, domain)) = word.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && word
            .chars()
            .all(|c| c.is_alphanumeric() || "@.-_+".contains(c))
}

fn redact_numbers(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            // Extend over digits, and single spaces or dashes between digits.
            let mut end = i;
            let mut digits = 0;
            while end < chars.len() {
                if chars[end].is_ascii_digit() {
                    digits += 1;
                    end += 1;
                } else if matches!(chars[end], ' ' | '-')
                    && chars.get(end + 1).is_some_and(char::is_ascii_digit)
                {
                    end += 1;
                } else {
                    break;
                }
            }
            if digits >= 8 {
                out.push_str("[NUMBER]");
            } else {
                out.extend(&chars[i..end]);
            }
            i = end;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn costs_add_input_and_output() {
        let c = cost(2_000, 500, 0.50, 1.50);
        assert!((c - 0.00175).abs() < 1e-12);
        assert_eq!(cost(0, 0, 3.0, 15.0), 0.0);
    }

    #[test]
    fn json_is_found_inside_prose_and_fences() {
        let reply =
            "Sure! Here it is:\n```json\n{\"a\": {\"b\": \"}\"}, \"c\": \"say \\\"hi\\\"\"}\n```";
        assert_eq!(
            extract_json(reply),
            Some("{\"a\": {\"b\": \"}\"}, \"c\": \"say \\\"hi\\\"\"}")
        );
        assert_eq!(extract_json("no json here"), None);
        assert_eq!(extract_json("{\"cut\": \"off"), None);
    }

    #[test]
    fn citations_are_checked_against_the_sources() {
        assert_eq!(citations("Fog [2] lifts [1][2].", 3), Ok(vec![2, 1]));
        assert_eq!(citations("Fog lifts.", 3), Err(CitationError::None));
        assert_eq!(citations("Fog [4].", 3), Err(CitationError::Unknown(4)));
        assert_eq!(citations("Fog [0].", 3), Err(CitationError::Unknown(0)));
        assert_eq!(citations("See [note] and [1].", 1), Ok(vec![1]));
    }

    #[test]
    fn backoff_doubles_up_to_the_cap() {
        let base = Duration::from_millis(500);
        let cap = Duration::from_secs(8);
        let waits: Vec<u128> = (0..6).map(|a| backoff(a, base, cap).as_millis()).collect();
        assert_eq!(waits, [500, 1000, 2000, 4000, 8000, 8000]);
        assert_eq!(backoff(1000, base, cap), cap);
    }

    #[test]
    fn history_keeps_the_system_message_and_the_newest() {
        let words = |m: &str| m.split_whitespace().count();
        let messages = [
            "be brief",
            "one two three",
            "four five",
            "six",
            "seven eight",
        ];
        assert_eq!(
            fit_history(&messages, 6, words),
            ["be brief", "six", "seven eight"]
        );
        assert_eq!(fit_history(&messages, 1, words), ["be brief"]);
        assert!(fit_history(&[], 10, words).is_empty());
    }

    #[test]
    fn redaction_hides_addresses_and_long_numbers() {
        assert_eq!(
            redact("Write to ann.lee@example.org, card 4111 1111-1111 1111, at 06:30 in 1870."),
            "Write to [EMAIL], card [NUMBER], at 06:30 in 1870."
        );
        assert_eq!(redact("a@b is no address"), "a@b is no address");
        assert_eq!(redact("Call 01234 567890 now"), "Call [NUMBER] now");
    }
}
