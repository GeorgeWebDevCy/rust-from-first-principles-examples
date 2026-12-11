// A tool call's name is a `String`, read from the model's JSON. String
// literals are `&str`, so a `String` can't be matched against them directly.
use ch32_llm::ToolCall;

fn run_tool(call: &ToolCall) -> &'static str {
    match call.function.name {
        "search" => "searched",
        "read" => "read",
        _ => "no such tool",
    }
}

fn main() {
    let _ = run_tool;
}
