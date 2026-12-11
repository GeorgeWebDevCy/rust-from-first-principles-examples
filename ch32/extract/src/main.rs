//! Structured output: the model fills in a JSON object that matches a schema,
//! and the program checks it with serde before trusting it, asking once more
//! if the reply doesn't fit.
use std::error::Error;
use std::process::ExitCode;

use ch32_llm::{Chat, Client, Message};
use serde::Deserialize;
use serde_json::json;

/// What the program wants from each log entry.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sighting {
    vessel: String,
    heading: Heading,
    hour: u8,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Heading {
    North,
    South,
    East,
    West,
}

/// The JSON Schema the server is asked to follow. It says the same as the
/// types above, for the model's benefit; serde still checks the result.
fn schema() -> serde_json::Value {
    json!({
        "type": "object",
        "properties": {
            "vessel": {"type": "string", "description": "the kind of vessel, in a word or two"},
            "heading": {"type": "string", "enum": ["north", "south", "east", "west"]},
            "hour": {"type": "integer", "minimum": 0, "maximum": 23},
        },
        "required": ["vessel", "heading", "hour"],
        "additionalProperties": false,
    })
}

/// Parses and checks a reply: valid JSON, the right fields, a real hour.
fn check(text: &str) -> Result<Sighting, String> {
    let sighting: Sighting = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if sighting.hour > 23 {
        return Err(format!("hour {} is not between 0 and 23", sighting.hour));
    }
    Ok(sighting)
}

async fn extract(client: &Client, entry: &str) -> Result<Sighting, Box<dyn Error>> {
    let mut chat = Chat::new(vec![
        Message::system(
            "Extract the sighting from the lighthouse log entry as JSON. \
             Use the 24-hour clock; noon is 12.",
        ),
        Message::user(entry),
    ])
    .temperature(0.0)
    .json_schema("sighting", schema());
    // A second try, with the problem explained, fixes most bad replies.
    for attempt in 1..=2 {
        let reply = client.chat(&chat).await?;
        match check(reply.message.content()) {
            Ok(sighting) => return Ok(sighting),
            Err(problem) => {
                eprintln!("attempt {attempt}: {problem}");
                chat.push(reply.message);
                chat.push(Message::user(format!(
                    "That reply is not valid: {problem}. Reply again with JSON only."
                )));
            }
        }
    }
    Err(format!("no valid sighting in {entry:?}").into())
}

#[tokio::main]
async fn main() -> ExitCode {
    let entries = [
        "At four in the morning the ferry passed, heading north.",
        "A fishing boat went by southwards at 22:00.",
        "Around noon a tanker crossed the bay, sailing west.",
    ];
    let client = match Client::from_env() {
        Ok(client) => client,
        Err(error) => {
            eprintln!("extract: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut failed = false;
    for entry in entries {
        match extract(&client, entry).await {
            Ok(s) => println!("{:02}:00  {:<14} {:?}", s.hour, s.vessel, s.heading),
            Err(error) => {
                eprintln!("extract: {error}");
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
