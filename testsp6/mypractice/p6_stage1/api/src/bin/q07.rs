use axum::{Json, Router};
use serde_json::{json, Value};
use stage1_practice::{database, serve, ApiError};
use axum::routing::post;
use serde::Deserialize;
use axum::http::HeaderMap;

#[derive(Deserialize)]
struct Draft { title: String }
async fn preview(headers: HeaderMap, Json(input): Json<Draft>) -> Result<Json<Value>, ApiError> {
    println!("handler entered");
    let client = headers.get("x-workshop-client").and_then(|v| v.to_str().ok()).unwrap_or("anonymous");
    Ok(Json(json!({"client": client, "title": input.title})))
}
#[tokio::main]
async fn main() {
    let pool = database().await;
    let app = Router::new().route("/preview", post(preview)).with_state(pool);
    serve(app, 7).await;
}
