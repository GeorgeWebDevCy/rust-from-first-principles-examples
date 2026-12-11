//! Tool calling: the model asks the program to run functions, the program runs
//! them and sends back the results, and the loop goes on until the model
//! answers. The model never runs anything itself.
use std::error::Error;
use std::process::ExitCode;

use ch32_llm::{Chat, Client, Message, Tool, ToolCall};
use serde::Deserialize;
use serde_json::json;

/// A small library, in memory.
const LIBRARY: [(&str, &str); 5] = [
    (
        "harbour",
        "Fog over the harbour. The ferry waits at the pier until the fog lifts.",
    ),
    (
        "fields",
        "Morning fog lies on the fields and along the river.",
    ),
    (
        "keeper",
        "The keeper lights the lamp when the fog comes in from the sea.",
    ),
    ("log", "Clear night. Ships passed at two and at four."),
    ("wheel", "The mill wheel turns all day beside the river."),
];

/// Most rounds of tool calls before giving up: a model can loop.
const MAX_ROUNDS: usize = 5;

fn tools() -> Vec<Tool> {
    vec![
        Tool::function(
            "search",
            "Lists the names of the documents that contain a word.",
            json!({"type": "object",
                   "properties": {"word": {"type": "string"}},
                   "required": ["word"]}),
        ),
        Tool::function(
            "read",
            "Returns the text of the document with this name.",
            json!({"type": "object",
                   "properties": {"name": {"type": "string"}},
                   "required": ["name"]}),
        ),
    ]
}

#[derive(Deserialize)]
struct Search {
    word: String,
}

#[derive(Deserialize)]
struct Read {
    name: String,
}

/// Runs one call. Mistakes, such as bad arguments or an unknown tool, become
/// the result, so the model can see them and try again.
fn run_tool(call: &ToolCall) -> String {
    let arguments = &call.function.arguments;
    match call.function.name.as_str() {
        "search" => match serde_json::from_str::<Search>(arguments) {
            Ok(Search { word }) => {
                let word = word.to_lowercase();
                let names: Vec<&str> = LIBRARY
                    .iter()
                    .filter(|(_, text)| {
                        text.to_lowercase()
                            .split(|c: char| !c.is_alphanumeric())
                            .any(|w| w == word)
                    })
                    .map(|(name, _)| *name)
                    .collect();
                if names.is_empty() {
                    String::from("no documents")
                } else {
                    names.join(", ")
                }
            }
            Err(error) => format!("error: bad arguments: {error}"),
        },
        "read" => match serde_json::from_str::<Read>(arguments) {
            Ok(Read { name }) => match LIBRARY.iter().find(|(n, _)| *n == name) {
                Some((_, text)) => text.to_string(),
                None => format!("error: no document named {name:?}"),
            },
            Err(error) => format!("error: bad arguments: {error}"),
        },
        other => format!("error: there is no tool named {other:?}"),
    }
}

async fn run(question: &str) -> Result<(), Box<dyn Error>> {
    let client = Client::from_env()?;
    let mut chat = Chat::new(vec![
        Message::system(
            "Answer questions about the library using the tools. \
             Name the documents your answer comes from.",
        ),
        Message::user(question),
    ])
    .temperature(0.0)
    .tools(tools());
    for _ in 0..MAX_ROUNDS {
        let reply = client.chat(&chat).await?;
        if reply.message.tool_calls.is_empty() {
            println!("{}", reply.message.content());
            return Ok(());
        }
        // The model's request goes into the conversation, then each result.
        let calls = reply.message.tool_calls.clone();
        chat.push(reply.message);
        for call in &calls {
            let result = run_tool(call);
            println!(
                "-> {}({}) = {result}",
                call.function.name, call.function.arguments
            );
            chat.push(Message::tool_result(&call.id, result));
        }
    }
    Err(format!("no answer after {MAX_ROUNDS} rounds of tool calls").into())
}

#[tokio::main]
async fn main() -> ExitCode {
    let question = std::env::args().nth(1).unwrap_or_else(|| {
        String::from("Which documents mention fog, and what does the keeper do then?")
    });
    match run(&question).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tools: {error}");
            ExitCode::FAILURE
        }
    }
}
