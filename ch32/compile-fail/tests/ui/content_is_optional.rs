// A reply that is only tool calls has no text, so `content` is an `Option`:
// the compiler makes you decide what an absent answer means.
use ch32_llm::Message;

fn words(reply: &Message) -> usize {
    reply.content.split_whitespace().count()
}

fn main() {
    let _ = words;
}
