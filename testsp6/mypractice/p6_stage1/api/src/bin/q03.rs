use axum::{extract::{Path, State}, routing::get, Json, Router};
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use stage1_practice::{database, serve, ApiError};

async fn show(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<Json<Value>, ApiError> {
    let result = sqlx::query("SELECT id, title FROM sessions WHERE id = $1")
        .bind(id).fetch_optional(&pool).await;
    let row = result.unwrap().unwrap();
    Ok(Json(json!({"id": row.get::<i64,_>("id"), "title": row.get::<String,_>("title")})))
}
#[tokio::main]
async fn main() {
    let pool = database().await;
    let app = Router::new().route("/sessions/{id}", get(show)).with_state(pool);
    serve(app, 3).await;
}
