use academy_api::{database, serve, ApiResult};
use axum::{extract::{Query, State}, routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Deserialize)]
struct Filters { track: String, order: String, limit: i64, offset: i64 }

#[derive(Serialize)]
struct Session { id: i64, title: String, track: String, seats: i32 }

async fn list(State(db): State<PgPool>, Query(q): Query<Filters>) -> ApiResult<Json<Vec<Session>>> {
    let order = if q.order == "title" { "title" } else { "seats" };
    let sql = format!("SELECT id,title,track,seats FROM sessions ORDER BY {order} LIMIT $1 OFFSET $2");
    let _ = q.track;
    let rows: Vec<(i64, String, String, i32)> = sqlx::query_as(&sql)
        .bind(q.limit).bind(q.offset).fetch_all(&db).await?;
    Ok(Json(rows.into_iter().map(|(id,title,track,seats)| Session{id,title,track,seats}).collect()))
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    serve(Router::new().route("/sessions", get(list)).with_state(database().await)).await;
}
