use axum::{Router, Json, http::StatusCode};
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::time::Duration;

pub type ApiError = (StatusCode, Json<Value>);
pub fn api_error(status: StatusCode, message: &str) -> ApiError {
    (status, Json(json!({"error": message})))
}
pub fn db_error(error: sqlx::Error) -> ApiError {
    eprintln!("database failure: {error}");
    api_error(StatusCode::INTERNAL_SERVER_ERROR, "database failure")
}
pub async fn database() -> PgPool {
    let url = std::env::var("DATABASE_URL").expect("Use bin/start-question N");
    PgPoolOptions::new().max_connections(5).acquire_timeout(Duration::from_secs(3))
        .connect(&url).await.expect("Database unavailable: run bin/prepare")
}
pub async fn serve(app: Router, question: u16) {
    let port = std::env::var("PORT").ok().map(|p| p.parse().expect("PORT must be a number"))
        .unwrap_or(8500 + question);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await
        .expect("Port unavailable: stop the earlier server or set PORT");
    println!("Question {question}: http://127.0.0.1:{port}");
    axum::serve(listener, app).await.expect("server failed");
}
