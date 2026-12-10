use academy_api::{database, serve, ApiResult, Failure};
use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use serde_json::{json, Value};
use sqlx::PgPool;
use tokio::time::{sleep, Duration};

async fn claim(State(db): State<PgPool>) -> ApiResult<Json<Value>> {
    let seats: i32 = sqlx::query_scalar("SELECT seats FROM sessions WHERE id=1").fetch_one(&db).await?;
    if seats == 0 { return Err(Failure(StatusCode::CONFLICT, "session is full")); }
    sleep(Duration::from_millis(180)).await;
    sqlx::query("UPDATE sessions SET seats=$1 WHERE id=1").bind(seats - 1).execute(&db).await?;
    Ok(Json(json!({"seats_remaining": seats - 1})))
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    serve(Router::new().route("/sessions/1/claim", post(claim)).with_state(database().await)).await;
}
