use axum::{extract::State, http::StatusCode, Json, Router};
use serde_json::{json, Value};
use sqlx::PgPool;
use stage1_practice::{api_error, database, db_error, serve, ApiError};
use axum::routing::post;
use serde::Deserialize;

#[derive(Deserialize)]
struct Draft { title: String, seats: i32 }
async fn create(State(pool): State<PgPool>, Json(input): Json<Draft>) -> Result<(StatusCode, Json<Value>), ApiError> {
    let id: i64 = sqlx::query_scalar("INSERT INTO sessions (title, seats, room_id) VALUES ($1, $2, 1) RETURNING id")
        .bind(&input.title).bind(input.seats).fetch_one(&pool).await.map_err(db_error)?;
    if input.title.trim().is_empty() || !(1..=20).contains(&input.seats) {
        return Err(api_error(StatusCode::UNPROCESSABLE_ENTITY, "invalid session"));
    }
    Ok((StatusCode::OK, Json(json!({"id": id, "title": input.title, "seats": input.seats}))))
}
#[tokio::main]
async fn main() {
    let pool = database().await;
    let app = Router::new().route("/sessions", post(create)).with_state(pool);
    serve(app, 4).await;
}
