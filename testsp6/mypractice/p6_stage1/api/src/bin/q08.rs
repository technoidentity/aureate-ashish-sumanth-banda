use axum::{extract::{Path, State}, http::StatusCode, Json, Router};
use sqlx::PgPool;
use stage1_practice::{api_error, database, db_error, serve, ApiError};
use axum::routing::patch;
use serde::Deserialize;

#[derive(Deserialize)]
struct Seats { seats: i32 }
async fn change(State(pool): State<PgPool>, Path(id): Path<i64>, Json(input): Json<Seats>) -> Result<StatusCode, ApiError> {
    if !(1..=20).contains(&input.seats) {
        return Err(api_error(StatusCode::UNPROCESSABLE_ENTITY, "invalid seats"));
    }
    let _result = sqlx::query("UPDATE sessions SET seats = $1 WHERE id = $2")
        .bind(input.seats).bind(id).execute(&pool).await.map_err(db_error)?;
    Ok(StatusCode::NO_CONTENT)
}
#[tokio::main]
async fn main() {
    let pool = database().await;
    let app = Router::new().route("/sessions/{id}/seats", patch(change)).with_state(pool);
    serve(app, 8).await;
}
