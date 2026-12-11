//! Retrieval with the hashing embedder, and asking with the fake server.
use lumen_ask::{Check, NOT_FOUND, ask, retrieve};
use lumen_core::{DocId, Index};
use lumen_embed::HashingEmbedder;
use lumen_llm::Client;
use lumen_llm::fake::{FakeReply, FakeServer};

fn library() -> Index {
    let mut index = Index::new();
    index.add(
        "harbour.txt",
        String::from("Fog over the harbour. The ferry waits."),
    );
    index.add(
        "keeper.md",
        String::from("The keeper lights the lamp when the fog comes in."),
    );
    index.add(
        "wheel.txt",
        String::from("The mill wheel turns all day beside the river."),
    );
    index
}

#[test]
fn the_closest_passages_come_first() {
    let index = library();
    let ids = [DocId(0), DocId(1), DocId(2)];
    let sources = retrieve(
        &index,
        &ids,
        "who lights the lamp",
        &HashingEmbedder::new(256),
        2,
    )
    .unwrap();
    assert_eq!(sources.len(), 2);
    assert_eq!(sources[0].path, "keeper.md");
    assert!(sources[0].similarity >= sources[1].similarity);
}

#[tokio::test]
async fn an_answer_and_its_citations_come_back() {
    let index = library();
    let sources = retrieve(&index, &[DocId(1)], "lamp", &HashingEmbedder::new(64), 3).unwrap();
    let server = FakeServer::start(vec![FakeReply::text("The keeper lights it [1].")]);
    let client = Client::new(server.url(), "test-model").unwrap();
    let answer = ask(&client, "Who lights the lamp?", &sources)
        .await
        .unwrap();
    assert_eq!(answer.text, "The keeper lights it [1].");
    assert_eq!(answer.check, Check::Cited(vec![1]));
    let sent = &server.requests()[0];
    assert_eq!(sent["temperature"], 0.0);
    let user = sent["messages"][1]["content"].as_str().unwrap();
    assert!(user.starts_with("<source id=\"1\" path=\"keeper.md\">"));
    assert!(user.ends_with("Question: Who lights the lamp?"));
}

#[tokio::test]
async fn with_no_sources_the_model_is_not_asked() {
    // No replies: any request would fail.
    let server = FakeServer::start(vec![]);
    let client = Client::new(server.url(), "test-model").unwrap();
    let answer = ask(&client, "Anything?", &[]).await.unwrap();
    assert_eq!(answer.text, NOT_FOUND);
    assert_eq!(answer.check, Check::NotFound);
    assert!(server.requests().is_empty());
}
