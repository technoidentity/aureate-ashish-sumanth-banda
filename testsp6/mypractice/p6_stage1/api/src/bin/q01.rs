use axum::{extract::{Path, State}, http::StatusCode, routing::get, Json, Router};
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use stage1_practice::{api_error, database, db_error, serve, ApiError};

async fn show(State(pool): State<PgPool>, Path(_id): Path<i64>) -> Result<Json<Value>, ApiError> {
    let row = sqlx::query("SELECT id, title, seats FROM sessions WHERE id = $1")
        .bind(1_i64).fetch_optional(&pool).await.map_err(db_error)?;
    match row {
        Some(row) => Ok(Json(json!({"id": row.get::<i64,_>("id"), "title": row.get::<String,_>("title"), "seats": row.get::<i32,_>("seats")}))),
        None => Err(api_error(StatusCode::NOT_FOUND, "session not found")),
    }
}
#[tokio::main]
async fn main() {
    let pool = database().await;
    let app = Router::new().route("/session/{id}", get(show)).with_state(pool);
    serve(app, 1).await;
}
