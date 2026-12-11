//! Chapter 24 exercises: solutions, checked by the tests at the bottom.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use axum::extract::{Path, Query, Request, State};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};

// Exercise 1: reading a request line.

/// The parts of an HTTP request line such as `GET /search?q=fog HTTP/1.1`.
#[derive(Debug, PartialEq)]
pub struct RequestLine<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub query: Option<&'a str>,
    pub version: &'a str,
}

/// Splits a request line into its parts, or returns `None` if it isn't one.
pub fn parse_request_line(line: &str) -> Option<RequestLine<'_>> {
    let mut parts = line.trim_end_matches(['\r', '\n']).split(' ');
    let (method, target, version) = (parts.next()?, parts.next()?, parts.next()?);
    let valid = parts.next().is_none()
        && !method.is_empty()
        && method.bytes().all(|b| b.is_ascii_uppercase())
        && target.starts_with('/')
        && version.starts_with("HTTP/");
    if !valid {
        return None;
    }
    let (path, query) = match target.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (target, None),
    };
    Some(RequestLine {
        method,
        path,
        query,
        version,
    })
}

// Exercise 2: a health check.

/// `GET /health` answers `{"status":"ok"}`.
pub fn health_app() -> Router {
    Router::new().route("/health", get(|| async { Json(json!({ "status": "ok" })) }))
}

// Exercise 3: checking the query string.

/// An error response: a status and a JSON body with a message.
pub struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

/// `GET /sum?a=1&b=2` answers `{"sum":3}`. A missing or invalid number is a 400 that
/// says which one.
pub fn sum_app() -> Router {
    async fn sum(Query(params): Query<HashMap<String, String>>) -> Result<Json<Value>, ApiError> {
        let number = |name: &str| -> Result<i64, ApiError> {
            let text = params
                .get(name)
                .ok_or_else(|| ApiError(StatusCode::BAD_REQUEST, format!("{name} is missing")))?;
            text.parse().map_err(|_| {
                ApiError(
                    StatusCode::BAD_REQUEST,
                    format!("{name} is not a whole number: {text:?}"),
                )
            })
        };
        let (a, b) = (number("a")?, number("b")?);
        let total = a.checked_add(b).ok_or_else(|| {
            ApiError(
                StatusCode::BAD_REQUEST,
                String::from("the sum is too large"),
            )
        })?;
        Ok(Json(json!({ "sum": total })))
    }
    Router::new().route("/sum", get(sum))
}

// Exercise 4: counting visits.

/// `POST /visits` counts a visit and answers the new count; `GET /visits` answers the
/// count without changing it.
pub fn visits_app() -> Router {
    async fn visit(State(count): State<Arc<AtomicU64>>) -> String {
        (count.fetch_add(1, Ordering::Relaxed) + 1).to_string()
    }
    async fn read(State(count): State<Arc<AtomicU64>>) -> String {
        count.load(Ordering::Relaxed).to_string()
    }
    Router::new()
        .route("/visits", get(read).post(visit))
        .with_state(Arc::new(AtomicU64::new(0)))
}

// Exercise 5: a key for every request.

/// Wraps `app` so that every request needs the header `x-api-key: {key}`. Others get a
/// 401 without reaching `app`.
pub fn protected(app: Router, key: &'static str) -> Router {
    app.layer(middleware::from_fn(
        move |request: Request, next: Next| async move {
            let given = request
                .headers()
                .get("x-api-key")
                .and_then(|v| v.to_str().ok());
            if given == Some(key) {
                next.run(request).await
            } else {
                ApiError(
                    StatusCode::UNAUTHORIZED,
                    String::from("a valid x-api-key header is needed"),
                )
                .into_response()
            }
        },
    ))
}

// Exercise 6: a key-value store.

type Store = Arc<RwLock<HashMap<String, String>>>;

/// `PUT /kv/{key}` stores the body (201 if new, 200 if replaced), `GET` returns it, and
/// `DELETE` removes it (204). A missing key is a 404.
pub fn kv_app() -> Router {
    async fn put(State(store): State<Store>, Path(key): Path<String>, body: String) -> StatusCode {
        match store.write().unwrap().insert(key, body) {
            None => StatusCode::CREATED,
            Some(_) => StatusCode::OK,
        }
    }
    async fn fetch(
        State(store): State<Store>,
        Path(key): Path<String>,
    ) -> Result<String, StatusCode> {
        store
            .read()
            .unwrap()
            .get(&key)
            .cloned()
            .ok_or(StatusCode::NOT_FOUND)
    }
    async fn delete(State(store): State<Store>, Path(key): Path<String>) -> StatusCode {
        match store.write().unwrap().remove(&key) {
            Some(_) => StatusCode::NO_CONTENT,
            None => StatusCode::NOT_FOUND,
        }
    }
    Router::new()
        .route("/kv/{key}", get(fetch).put(put).delete(delete))
        .with_state(Store::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn call(
        app: &Router,
        method: &str,
        uri: &str,
        key: Option<&str>,
        body: &str,
    ) -> (StatusCode, String) {
        let mut request = Request::builder().method(method).uri(uri);
        if let Some(key) = key {
            request = request.header("x-api-key", key);
        }
        let request = request.body(Body::from(body.to_string())).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[test]
    fn request_lines_are_split() {
        assert_eq!(
            parse_request_line("GET /search?q=fog HTTP/1.1\r\n"),
            Some(RequestLine {
                method: "GET",
                path: "/search",
                query: Some("q=fog"),
                version: "HTTP/1.1"
            })
        );
        assert_eq!(parse_request_line("POST / HTTP/1.0").unwrap().query, None);
        for bad in [
            "",
            "GET",
            "GET /",
            "get / HTTP/1.1",
            "GET search HTTP/1.1",
            "GET / HTTP/1.1 extra",
            "GET / FTP",
        ] {
            assert_eq!(parse_request_line(bad), None, "{bad:?}");
        }
    }

    #[tokio::test]
    async fn health_says_ok() {
        assert_eq!(
            call(&health_app(), "GET", "/health", None, "").await,
            (StatusCode::OK, String::from(r#"{"status":"ok"}"#))
        );
    }

    #[tokio::test]
    async fn sums_are_checked() {
        let app = sum_app();
        assert_eq!(
            call(&app, "GET", "/sum?a=2&b=40", None, "").await.1,
            r#"{"sum":42}"#
        );
        let (status, text) = call(&app, "GET", "/sum?a=2", None, "").await;
        assert_eq!(
            (status, text.as_str()),
            (StatusCode::BAD_REQUEST, r#"{"error":"b is missing"}"#)
        );
        let (status, text) = call(&app, "GET", "/sum?a=x&b=1", None, "").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(text.contains(r#"a is not a whole number"#), "{text}");
        let max = i64::MAX;
        assert_eq!(
            call(&app, "GET", &format!("/sum?a={max}&b=1"), None, "")
                .await
                .0,
            StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn visits_are_counted() {
        let app = visits_app();
        assert_eq!(call(&app, "GET", "/visits", None, "").await.1, "0");
        for expected in ["1", "2", "3"] {
            assert_eq!(call(&app, "POST", "/visits", None, "").await.1, expected);
        }
        assert_eq!(call(&app, "GET", "/visits", None, "").await.1, "3");
    }

    #[tokio::test]
    async fn requests_need_the_key() {
        let app = protected(health_app(), "s3cret");
        assert_eq!(
            call(&app, "GET", "/health", Some("s3cret"), "").await.0,
            StatusCode::OK
        );
        assert_eq!(
            call(&app, "GET", "/health", Some("wrong"), "").await.0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            call(&app, "GET", "/health", None, "").await.0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[tokio::test]
    async fn the_store_stores() {
        let app = kv_app();
        assert_eq!(
            call(&app, "GET", "/kv/title", None, "").await.0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            call(&app, "PUT", "/kv/title", None, "Fog").await.0,
            StatusCode::CREATED
        );
        assert_eq!(
            call(&app, "PUT", "/kv/title", None, "Harbour").await.0,
            StatusCode::OK
        );
        assert_eq!(
            call(&app, "GET", "/kv/title", None, "").await,
            (StatusCode::OK, String::from("Harbour"))
        );
        assert_eq!(
            call(&app, "DELETE", "/kv/title", None, "").await.0,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            call(&app, "DELETE", "/kv/title", None, "").await.0,
            StatusCode::NOT_FOUND
        );
    }
}
