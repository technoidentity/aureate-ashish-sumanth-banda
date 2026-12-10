use academy_api::{database, serve, ApiResult, Failure};
use axum::{
    extract::{Path, State}, http::StatusCode, response::{IntoResponse, Response},
    routing::{get, post}, Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;

#[derive(Deserialize)]
struct NewSession {
    title: String,
    seats: u16,
}

async fn create(State(db): State<PgPool>, Json(body): Json<NewSession>) -> ApiResult<Response> {
    let seats = i32::from(body.seats);
    let id: i64 = sqlx::query_scalar("INSERT INTO sessions(title,seats) VALUES($1,$2) RETURNING id")
        .bind(&body.title).bind(seats).fetch_one(&db).await?;
    Ok((StatusCode::OK, Json(json!({"id": id, "title": body.title, "seats": seats}))).into_response())
}

async fn read(State(db): State<PgPool>, Path(id): Path<i64>) -> ApiResult<Json<Value>> {
    let (title, seats): (String, i32) = sqlx::query_as("SELECT title,seats FROM sessions WHERE id=$1")
        .bind(id).fetch_optional(&db).await?.ok_or(Failure(StatusCode::NOT_FOUND, "session not found"))?;
    Ok(Json(json!({"id": id, "title": title, "seats": seats})))
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    serve(Router::new().route("/sessions", post(create))
        .route("/sessions/{id}", get(read)).with_state(database().await)).await;
}
