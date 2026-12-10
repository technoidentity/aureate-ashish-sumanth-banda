use axum::{http::StatusCode, Json, Router};
use serde_json::{json, Value};
use stage1_practice::{api_error, database, serve, ApiError};
use axum::routing::post;
use serde::Deserialize;

#[derive(Deserialize)]
struct Draft { title: String }
fn has_title(title: String) -> bool { !title.trim().is_empty() }
async fn preview(Json(input): Json<Draft>) -> Result<Json<Value>, ApiError> {
    if !has_title(input.title) {
        return Err(api_error(StatusCode::UNPROCESSABLE_ENTITY, "title required"));
    }
    Ok(Json(json!({"original": input.title, "normalized": input.title.trim()})))
}
#[tokio::main]
async fn main() {
    let pool = database().await;
    let app = Router::new().route("/preview", post(preview)).with_state(pool);
    serve(app, 5).await;
}
