//! The HTTP interface, called in-process: each request goes straight to the router,
//! with no network.
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use lumen_core::{Index, Words};
use lumen_server::Shared;
use lumen_server::http::{MAX_TOP, router};
use serde_json::{Value, json};
use tower::ServiceExt;

fn app() -> Router {
    let mut index = Index::new();
    index.add("a.txt", String::from("Fog over the harbour.\nFog again."));
    index.add("b.txt", String::from("Ships in the harbour."));
    index.add("c.txt", String::from("Gulls over the sea."));
    router(Arc::new(Shared { index, top: 10 }))
}

/// Sends one GET request and returns the status and the body as JSON.
async fn get(app: Router, uri: &str) -> (StatusCode, Value) {
    let request = Request::get(uri).body(Body::empty()).unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn health_reports_the_document_count() {
    let (status, body) = get(app(), "/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "status": "ok", "documents": 3 }));
}

#[tokio::test]
async fn search_returns_the_best_matches() {
    let (status, body) = get(app(), "/search?q=fog%20OR%20gulls").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "query": "fog OR gulls",
            "hits": [
                { "id": 0, "path": "a.txt", "title": "Fog over the harbour.", "score": 2.0 },
                { "id": 2, "path": "c.txt", "title": "Gulls over the sea.", "score": 1.0 },
            ],
        })
    );
}

#[tokio::test]
async fn top_limits_the_matches() {
    let (_, body) = get(app(), "/search?q=harbour&top=1").await;
    assert_eq!(body["hits"].as_array().unwrap().len(), 1);
    assert_eq!(body["hits"][0]["path"], "a.txt");
}

#[tokio::test]
async fn top_is_capped() {
    let mut index = Index::<Words>::new();
    for i in 0..MAX_TOP + 20 {
        index.add(&format!("{i:03}.txt"), String::from("fog"));
    }
    let app = router(Arc::new(Shared { index, top: 10 }));
    let (_, body) = get(app, "/search?q=fog&top=1000").await;
    assert_eq!(body["hits"].as_array().unwrap().len(), MAX_TOP);
}

#[tokio::test]
async fn bad_requests_get_json_errors() {
    let (status, body) = get(app(), "/search?q=fog%20AND").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, json!({ "error": "the query ends too early" }));

    let (status, body) = get(app(), "/search").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body,
        json!({ "error": "Failed to deserialize query string: missing field `q`" })
    );

    let (status, body) = get(app(), "/search?q=fog&top=many").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("top"), "{body}");
}

#[tokio::test]
async fn documents_are_described_by_id() {
    let (status, body) = get(app(), "/documents/1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({ "id": 1, "path": "b.txt", "title": "Ships in the harbour.", "words": 4 })
    );

    let (status, body) = get(app(), "/documents/7").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({ "error": "no document with id 7" }));

    let (status, body) = get(app(), "/documents/seven").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("seven"), "{body}");
}

#[tokio::test]
async fn unknown_pages_are_not_found() {
    let (status, body) = get(app(), "/nowhere").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({ "error": "no such page" }));
}
