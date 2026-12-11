//! The HTTP interface: the same searches as the line protocol, as a JSON API.
//!
//! - `GET /health` says the server is up and how many documents it holds.
//! - `GET /search?q=QUERY&top=N` runs a query and returns the best matches.
//! - `GET /documents/{id}` describes one document.
//!
//! Every error is a JSON object with an `error` field, and a status saying what kind
//! of error it is.
use std::future::Future;
use std::io;
use std::sync::Arc;
use std::time::Instant;

use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query as Params, Request, State};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use lumen_core::{Count, DocId, Query, Tokenizer};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;

use crate::Shared;

/// The most matches one request may ask for, however large its `top`.
pub const MAX_TOP: usize = 100;

/// The service: every route, the logging layer and the shared index.
pub fn router<T>(shared: Arc<Shared<T>>) -> Router
where
    T: Tokenizer + Send + Sync + 'static,
{
    Router::new()
        .route("/health", get(health::<T>))
        .route("/search", get(search::<T>))
        .route("/documents/{id}", get(document::<T>))
        .fallback(no_such_page)
        .layer(middleware::from_fn(log_requests))
        .with_state(shared)
}

/// Serves HTTP on `listener` until `shutdown` completes, then lets the requests in
/// progress finish.
pub async fn serve_http<T>(
    listener: TcpListener,
    shared: Arc<Shared<T>>,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()>
where
    T: Tokenizer + Send + Sync + 'static,
{
    axum::serve(listener, router(shared))
        .with_graceful_shutdown(shutdown)
        .await
}

/// What can go wrong with a request, and the status each kind gets.
#[derive(Debug)]
pub enum ApiError {
    BadRequest(String),
    NotFound(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            ApiError::NotFound(message) => (StatusCode::NOT_FOUND, message),
        };
        (status, Json(serde_json::json!({ "error": message }))).into_response()
    }
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
    documents: usize,
}

async fn health<T>(State(shared): State<Arc<Shared<T>>>) -> Json<Health>
where
    T: Tokenizer + Send + Sync + 'static,
{
    Json(Health {
        status: "ok",
        documents: shared.index.len(),
    })
}

#[derive(Deserialize)]
struct SearchParams {
    q: String,
    top: Option<usize>,
}

#[derive(Serialize)]
struct Results {
    query: String,
    hits: Vec<Match>,
}

#[derive(Serialize)]
struct Match {
    id: usize,
    path: String,
    title: String,
    score: f64,
}

async fn search<T>(
    State(shared): State<Arc<Shared<T>>>,
    params: Result<Params<SearchParams>, QueryRejection>,
) -> Result<Json<Results>, ApiError>
where
    T: Tokenizer + Send + Sync + 'static,
{
    // Taking the rejection ourselves keeps every error in the same JSON shape.
    let Params(params) = params.map_err(|rejection| ApiError::BadRequest(rejection.body_text()))?;
    let query = Query::parse(&params.q).map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let top = params.top.unwrap_or(shared.top).min(MAX_TOP);
    let hits = query
        .ranked(&shared.index, &Count)
        .into_iter()
        .take(top)
        .filter_map(|(id, score)| {
            let document = shared.index.document(id)?;
            Some(Match {
                id: id.0,
                path: document.path().to_owned(),
                title: document.title().to_owned(),
                score,
            })
        })
        .collect();
    Ok(Json(Results {
        query: params.q,
        hits,
    }))
}

#[derive(Serialize)]
struct DocumentInfo {
    id: usize,
    path: String,
    title: String,
    words: usize,
}

async fn document<T>(
    State(shared): State<Arc<Shared<T>>>,
    id: Result<Path<usize>, PathRejection>,
) -> Result<Json<DocumentInfo>, ApiError>
where
    T: Tokenizer + Send + Sync + 'static,
{
    let Path(id) = id.map_err(|rejection| ApiError::BadRequest(rejection.body_text()))?;
    let document = shared
        .index
        .document(DocId(id))
        .ok_or_else(|| ApiError::NotFound(format!("no document with id {id}")))?;
    Ok(Json(DocumentInfo {
        id,
        path: document.path().to_owned(),
        title: document.title().to_owned(),
        words: document.word_count(),
    }))
}

async fn no_such_page() -> ApiError {
    ApiError::NotFound(String::from("no such page"))
}

/// Logs each request's method, path, status and time taken. The query string isn't
/// logged: it holds what people searched for.
async fn log_requests(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let started = Instant::now();
    let response = next.run(request).await;
    tracing::info!(
        %method,
        path,
        status = response.status().as_u16(),
        elapsed = ?started.elapsed(),
        "request"
    );
    response
}
