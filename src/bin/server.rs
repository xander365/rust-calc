//! HTTP server: `POST /api/calculate` plus the built frontend from `web/dist`.

use axum::{http::StatusCode, routing::post, Json, Router};
use rust_calc::calculate;
use serde::{Deserialize, Serialize};
use std::env;
use tower_http::services::{ServeDir, ServeFile};

#[derive(Deserialize)]
struct CalculateRequest {
    /// Whitespace-separated tokens, e.g. `"2 ^ 10"` or `"sqrt 81"`.
    expression: String,
}

#[derive(Serialize)]
#[serde(untagged)]
enum CalculateResponse {
    Ok { result: f64 },
    Err { error: &'static str },
}

async fn calculate_handler(
    Json(request): Json<CalculateRequest>,
) -> (StatusCode, Json<CalculateResponse>) {
    let args: Vec<&str> = request.expression.split_whitespace().collect();
    match calculate(&args) {
        Ok(result) => (StatusCode::OK, Json(CalculateResponse::Ok { result })),
        Err(error) => (StatusCode::BAD_REQUEST, Json(CalculateResponse::Err { error })),
    }
}

fn app(static_dir: &str) -> Router {
    let index = format!("{static_dir}/index.html");
    Router::new()
        .route("/api/calculate", post(calculate_handler))
        .fallback_service(ServeDir::new(static_dir).fallback(ServeFile::new(index)))
}

#[tokio::main]
async fn main() {
    let addr = env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let static_dir = env::var("STATIC_DIR").unwrap_or_else(|_| "web/dist".into());
    let listener = tokio::net::TcpListener::bind(&addr).await.expect("failed to bind address");
    println!("Listening on http://{addr} (static files from {static_dir})");
    axum::serve(listener, app(&static_dir)).await.expect("server error");
}

#[cfg(test)]
mod tests {
    use super::app;
    use axum::{body::Body, http::{Request, StatusCode}};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn post(expression: &str) -> (StatusCode, serde_json::Value) {
        let body = serde_json::json!({ "expression": expression }).to_string();
        let request = Request::post("/api/calculate")
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap();
        let response = app("web/dist").oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn evaluates_expressions() {
        assert_eq!(post("2 ^ 10").await, (StatusCode::OK, serde_json::json!({ "result": 1024.0 })));
        assert_eq!(post("  sqrt   81 ").await, (StatusCode::OK, serde_json::json!({ "result": 9.0 })));
    }

    #[tokio::test]
    async fn reports_errors() {
        assert_eq!(
            post("1 / 0").await,
            (StatusCode::BAD_REQUEST, serde_json::json!({ "error": "division by zero" }))
        );
    }
}
