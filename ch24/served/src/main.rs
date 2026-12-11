//! A real server on a real port: logging with `tracing`, a middleware layer, graceful
//! shutdown, and a client made with `reqwest`.
use std::time::Duration;

use axum::extract::Request;
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tracing::{info, warn};

/// Logs every request's method, path and status. A middleware sees the request before
/// the handler, and the response after it.
async fn log_requests(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let response = next.run(request).await;
    let status = response.status();
    if status.is_success() {
        info!(%method, %path, %status, "request");
    } else {
        warn!(%method, %path, %status, "request failed");
    }
    response
}

async fn hello() -> &'static str {
    "Hello from axum\n"
}

#[derive(Deserialize)]
struct Echo {
    words: Vec<String>,
}

async fn count(Json(echo): Json<Echo>) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "count": echo.words.len() }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Log lines go to standard output, without times or colours so they're repeatable.
    tracing_subscriber::fmt()
        .with_writer(std::io::stdout)
        .without_time()
        .with_target(false)
        .with_ansi(false)
        .init();

    let app = Router::new()
        .route("/", get(hello))
        .route("/count", axum::routing::post(count))
        .layer(middleware::from_fn(log_requests));

    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let (stop, stopped) = oneshot::channel::<()>();
    let server = tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = stopped.await;
            })
            .await
    });
    info!("listening");

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;
    let base = format!("http://{address}");

    let text = client.get(&base).send().await?.text().await?;
    println!("GET / said: {text:?}");

    let reply: serde_json::Value = client
        .post(format!("{base}/count"))
        .json(&serde_json::json!({ "words": ["fog", "over", "the", "harbour"] }))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    println!("POST /count said: {reply}");

    let missing = client.get(format!("{base}/missing")).send().await?;
    println!("GET /missing: {}", missing.status());

    // Stop accepting, let open requests finish, then return.
    stop.send(()).ok();
    server.await??;
    info!("stopped");
    Ok(())
}
