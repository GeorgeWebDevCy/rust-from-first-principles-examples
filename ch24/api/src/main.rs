//! A JSON API with axum: routes, extractors, shared state and errors that become
//! responses. It's called here without any network, the way its tests call it.
use std::sync::{Arc, RwLock};

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use http_body_util::BodyExt;
use serde::{Deserialize, Serialize};
use tower::ServiceExt;

#[derive(Clone, Serialize, Deserialize)]
struct Book {
    title: String,
    year: u16,
}

/// What every handler can see: the books, behind a lock because `add` changes them.
#[derive(Clone, Default)]
struct AppState {
    books: Arc<RwLock<Vec<Book>>>,
}

/// The query string of `GET /books`, such as `?title=light`.
#[derive(Deserialize)]
struct Filter {
    title: Option<String>,
}

/// Everything a handler can fail with, and the response for each.
enum ApiError {
    NoSuchBook(usize),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::NoSuchBook(id) => {
                let body = serde_json::json!({ "error": format!("no book with id {id}") });
                (StatusCode::NOT_FOUND, Json(body)).into_response()
            }
        }
    }
}

/// `GET /books`: every book, or those whose title contains `?title=`.
async fn list(State(state): State<AppState>, Query(filter): Query<Filter>) -> Json<Vec<Book>> {
    let books = state.books.read().unwrap();
    let wanted = filter.title.unwrap_or_default().to_lowercase();
    let found = books
        .iter()
        .filter(|book| book.title.to_lowercase().contains(&wanted))
        .cloned()
        .collect();
    Json(found)
}

/// `GET /books/{id}`: one book, or a 404 with a JSON error.
async fn one(State(state): State<AppState>, Path(id): Path<usize>) -> Result<Json<Book>, ApiError> {
    let books = state.books.read().unwrap();
    books
        .get(id)
        .cloned()
        .map(Json)
        .ok_or(ApiError::NoSuchBook(id))
}

/// `POST /books`: adds the book in the JSON body, and returns its id.
async fn add(State(state): State<AppState>, Json(book): Json<Book>) -> (StatusCode, Json<usize>) {
    let mut books = state.books.write().unwrap();
    books.push(book);
    (StatusCode::CREATED, Json(books.len() - 1))
}

fn app(state: AppState) -> Router {
    Router::new()
        .route("/books", get(list).post(add))
        .route("/books/{id}", get(one))
        .with_state(state)
}

/// Sends one request straight to the router, and returns the status and body.
async fn send(app: &Router, method: &str, uri: &str, json: Option<&str>) -> (StatusCode, String) {
    let body = json.map_or_else(Body::empty, |text| Body::from(text.to_string()));
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(body)
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::main]
async fn main() {
    let app = app(AppState::default());
    let requests = [
        (
            "POST",
            "/books",
            Some(r#"{"title": "The Lighthouse", "year": 2025}"#),
        ),
        (
            "POST",
            "/books",
            Some(r#"{"title": "Harbour Lights", "year": 2026}"#),
        ),
        ("GET", "/books", None),
        ("GET", "/books?title=LIGHTHOUSE", None),
        ("GET", "/books/1", None),
        ("GET", "/books/9", None),
        ("GET", "/books/nine", None),
        ("POST", "/books", Some(r#"{"title": "No year"}"#)),
        ("POST", "/books", Some("not json")),
        ("DELETE", "/books", None),
        ("GET", "/nowhere", None),
    ];
    for (method, uri, body) in requests {
        let (status, text) = send(&app, method, uri, body).await;
        println!("{method} {uri} -> {status}");
        if !text.is_empty() {
            println!("  {text}");
        }
    }
}
