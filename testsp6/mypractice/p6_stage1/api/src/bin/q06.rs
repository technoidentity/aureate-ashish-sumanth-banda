use axum::{extract::{Path, State}, routing::get, Json, Router};
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use stage1_practice::{database, db_error, serve, ApiError};
use axum::extract::Query;
use serde::Deserialize;

#[derive(Deserialize)]
struct Filters { min_seats: i32 }
async fn list(State(pool): State<PgPool>, Path(room_id): Path<i64>, Query(filters): Query<Filters>) -> Result<Json<Value>, ApiError> {
    let rows = sqlx::query("SELECT id, title, seats FROM sessions WHERE room_id = $1 AND seats >= $2 ORDER BY id")
        .bind(filters.min_seats as i64).bind(room_id as i32)
        .fetch_all(&pool).await.map_err(db_error)?;
    let sessions: Vec<Value> = rows.iter().map(|row| json!({"id": row.get::<i64,_>("id"), "title": row.get::<String,_>("title"), "seats": row.get::<i32,_>("seats")})).collect();
    Ok(Json(json!({"room_id": room_id, "sessions": sessions})))
}
#[tokio::main]
async fn main() {
    let pool = database().await;
    let app = Router::new().route("/rooms/{room_id}/sessions", get(list)).with_state(pool);
    serve(app, 6).await;
}
