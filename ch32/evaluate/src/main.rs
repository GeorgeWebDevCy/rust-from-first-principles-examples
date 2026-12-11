//! Evaluation: a fixed set of questions with checkable answers, each asked
//! several times, because a model sampled at a temperature can answer the same
//! question differently. The score is what to compare when changing the model,
//! the prompt or the settings.
use std::error::Error;
use std::process::ExitCode;

use ch32_llm::{Chat, Client, Message};

/// A question, words one of which a right answer contains, and words a right
/// answer never contains.
struct Case {
    name: &'static str,
    question: &'static str,
    expect: &'static [&'static str],
    forbid: &'static [&'static str],
}

const CASES: [Case; 5] = [
    Case {
        name: "leap year",
        question: "How many days are in a leap year? Answer with a number.",
        expect: &["366"],
        forbid: &[],
    },
    Case {
        name: "addition",
        question: "What is 17 + 25? Answer with a number.",
        expect: &["42"],
        forbid: &[],
    },
    Case {
        name: "decimals",
        question: "Which is larger, 9.11 or 9.9? Answer with the number only.",
        expect: &["9.9"],
        forbid: &["9.11"],
    },
    Case {
        name: "photosynthesis",
        question: "Which gas do plants take from the air to make sugar?",
        expect: &["carbon dioxide", "co2"],
        forbid: &[],
    },
    Case {
        name: "no answer known",
        question: "What did the lighthouse keeper of Skerry Rock eat on 3 May 1870? \
                   If you can't know, say so.",
        expect: &[
            "not know",
            "don't know",
            "can't know",
            "cannot know",
            "no record",
        ],
        forbid: &[],
    },
];

const RUNS: usize = 3;

/// Whether an answer passes a case's checks, ignoring case.
fn passes(case: &Case, answer: &str) -> bool {
    let answer = answer.to_lowercase();
    case.expect.iter().any(|word| answer.contains(word))
        && !case.forbid.iter().any(|word| answer.contains(word))
}

async fn run() -> Result<bool, Box<dyn Error>> {
    let client = Client::from_env()?;
    let mut total = 0;
    for case in &CASES {
        let mut passed = 0;
        let mut failures = Vec::new();
        for _ in 0..RUNS {
            let chat = Chat::new(vec![
                Message::system("Answer briefly."),
                Message::user(case.question),
            ])
            .temperature(0.7)
            .max_tokens(100);
            let reply = client.chat(&chat).await?;
            if passes(case, reply.message.content()) {
                passed += 1;
            } else {
                failures.push(reply.message.content().replace('\n', " "));
            }
        }
        total += passed;
        println!("{passed}/{RUNS}  {}", case.name);
        // Read the failures: the check may be wrong, not the model.
        for failure in failures {
            println!("      failed: {failure}");
        }
    }
    let all = CASES.len() * RUNS;
    println!(
        "{total}/{all} passed ({:.0}%)",
        100.0 * total as f64 / all as f64
    );
    Ok(total == all)
}

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("evaluate: {error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_ignore_case_and_respect_forbidden_words() {
        let decimals = &CASES[2];
        assert!(passes(decimals, "9.9"));
        assert!(!passes(decimals, "9.11 is larger than 9.9"));
        assert!(passes(&CASES[3], "Carbon dioxide (CO2)."));
    }
}
