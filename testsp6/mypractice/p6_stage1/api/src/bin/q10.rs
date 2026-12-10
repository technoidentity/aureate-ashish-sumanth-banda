use axum::{extract::{Path, State}, http::StatusCode, routing::get, Json, Router};
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use stage1_practice::{api_error, database, db_error, serve, ApiError};
use axum::routing::post;
use serde::Deserialize;
use axum::response::{Response, IntoResponse};

#[derive(Deserialize)]
struct Draft { title: String, seats: i32, room_id: i64 }
async fn create(State(pool): State<PgPool>, Json(input): Json<Draft>) -> Result<Response, ApiError> {
    let title = input.title.trim();
    if title.is_empty() || !(1..=20).contains(&input.seats) {
        return Err(api_error(StatusCode::UNPROCESSABLE_ENTITY, "invalid session"));
    }
    let room: Option<i64> = sqlx::query_scalar("SELECT id FROM rooms WHERE id = $1")
        .bind(input.room_id).fetch_optional(&pool).await.map_err(db_error)?;
    // Finish the missing-room handling before the insert.
    let _ = room;
    let id: i64 = sqlx::query_scalar("INSERT INTO sessions (title, seats, room_id) VALUES ($1, $2, $3) RETURNING id")
        .bind(title).bind(input.seats).bind(input.room_id).fetch_one(&pool).await.map_err(db_error)?;
    Ok((StatusCode::OK, Json(json!({"id": id, "title": title, "seats": input.seats, "room_id": input.room_id}))).into_response())
}
async fn show(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<Json<Value>, ApiError> {
    let row = sqlx::query("SELECT id, title, seats, room_id FROM sessions WHERE id = $1")
        .bind(id).fetch_optional(&pool).await.map_err(db_error)?
        .ok_or(api_error(StatusCode::NOT_FOUND, "session not found"))?;
    Ok(Json(json!({"id": row.get::<i64,_>("id"), "title": row.get::<String,_>("title"), "seats": row.get::<i32,_>("seats"), "room_id": row.get::<i64,_>("room_id")})))
}
#[tokio::main]
async fn main() {
    let pool = database().await;
    let app = Router::new().route("/sessions", post(create)).route("/sessions/{id}", get(show)).with_state(pool);
    serve(app, 10).await;
}
