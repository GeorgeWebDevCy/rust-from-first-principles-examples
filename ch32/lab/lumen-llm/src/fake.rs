//! A fake model server for tests: it speaks the chat-completions protocol, but
//! its replies are chosen in advance, and it records every request it gets.
//! Tests of programs that use a model run fast, offline and the same every
//! time, and can check exactly what the program sent.
use std::collections::VecDeque;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use serde_json::{Value, json};

/// One reply the fake server will give.
#[derive(Debug, Clone)]
pub enum FakeReply {
    /// A complete JSON response.
    Json(Value),
    /// An error status with a body, as a busy or misconfigured server sends.
    Status(u16, String),
    /// A streamed reply: each value becomes one `data:` event, then `[DONE]`.
    Stream(Vec<Value>),
}

impl FakeReply {
    /// A plain text answer, with token counts.
    pub fn text(content: &str) -> FakeReply {
        FakeReply::Json(json!({
            "choices": [{"index": 0, "finish_reason": "stop",
                "message": {"role": "assistant", "content": content}}],
            "usage": {"prompt_tokens": 20, "completion_tokens": 10, "total_tokens": 30},
        }))
    }

    /// A request to call one tool.
    pub fn tool_call(id: &str, name: &str, arguments: Value) -> FakeReply {
        FakeReply::Json(json!({
            "choices": [{"index": 0, "finish_reason": "tool_calls",
                "message": {"role": "assistant", "content": null,
                    "tool_calls": [{"id": id, "type": "function",
                        "function": {"name": name, "arguments": arguments.to_string()}}]}}],
            "usage": {"prompt_tokens": 40, "completion_tokens": 12, "total_tokens": 52},
        }))
    }

    /// A text answer streamed in `pieces`.
    pub fn streamed(pieces: &[&str]) -> FakeReply {
        let mut chunks: Vec<Value> = pieces
            .iter()
            .map(|piece| {
                json!({"choices": [{"index": 0, "delta": {"content": piece},
                    "finish_reason": null}]})
            })
            .collect();
        chunks.push(json!({"choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}]}));
        chunks.push(json!({"choices": [],
            "usage": {"prompt_tokens": 20, "completion_tokens": pieces.len()}}));
        FakeReply::Stream(chunks)
    }
}

#[derive(Clone)]
struct Shared {
    replies: Arc<Mutex<VecDeque<FakeReply>>>,
    requests: Arc<Mutex<Vec<Value>>>,
}

/// A running fake server. It stops when the test process ends.
pub struct FakeServer {
    url: String,
    requests: Arc<Mutex<Vec<Value>>>,
}

impl FakeServer {
    /// Starts a server on a free local port, on its own thread, that answers
    /// requests with `replies` in order, then with status 500.
    pub fn start(replies: Vec<FakeReply>) -> FakeServer {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
        listener
            .set_nonblocking(true)
            .expect("a non-blocking socket");
        let url = format!("http://{}/v1", listener.local_addr().expect("an address"));
        let shared = Shared {
            replies: Arc::new(Mutex::new(replies.into())),
            requests: Arc::new(Mutex::new(Vec::new())),
        };
        let requests = Arc::clone(&shared.requests);
        let app = Router::new()
            .route("/v1/chat/completions", post(answer))
            .with_state(shared);
        // Its own thread and runtime, so it works in plain tests and async ones.
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("a runtime");
            runtime.block_on(async move {
                let listener =
                    tokio::net::TcpListener::from_std(listener).expect("a tokio listener");
                axum::serve(listener, app).await.expect("the fake server");
            });
        });
        FakeServer { url, requests }
    }

    /// The base URL to give a client, ending in `/v1`.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The JSON bodies of the requests received so far.
    pub fn requests(&self) -> Vec<Value> {
        self.requests.lock().expect("the request log").clone()
    }
}

async fn answer(State(shared): State<Shared>, body: String) -> Response {
    let request: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    shared
        .requests
        .lock()
        .expect("the request log")
        .push(request);
    let next = shared.replies.lock().expect("the replies").pop_front();
    match next {
        Some(FakeReply::Json(value)) => axum::Json(value).into_response(),
        Some(FakeReply::Status(code, body)) => {
            let code = StatusCode::from_u16(code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            (code, body).into_response()
        }
        Some(FakeReply::Stream(chunks)) => {
            let mut text: String = chunks
                .iter()
                .map(|chunk| format!("data: {chunk}\n\n"))
                .collect();
            text.push_str("data: [DONE]\n\n");
            ([(header::CONTENT_TYPE, "text/event-stream")], text).into_response()
        }
        None => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "the fake has no more replies",
        )
            .into_response(),
    }
}
