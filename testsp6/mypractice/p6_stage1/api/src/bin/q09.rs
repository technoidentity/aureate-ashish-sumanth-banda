use axum::{extract::State, http::StatusCode, Json, Router};
use serde_json::{json, Value};
use sqlx::PgPool;
use stage1_practice::{api_error, database, db_error, serve, ApiError};
use axum::{extract::Request, middleware::{self, Next}, response::{Response, IntoResponse}, routing::post};

async fn maintenance(req: Request, next: Next) -> Response {
    let blocked = req.headers().get("x-maintenance").and_then(|h| h.to_str().ok()) == Some("on");
    let response = next.run(req).await;
    if blocked {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "maintenance").into_response();
    }
    response
}
async fn visit(State(pool): State<PgPool>) -> Result<Json<Value>, ApiError> {
    println!("handler entered");
    let count: i32 = sqlx::query_scalar("UPDATE visits SET count = count + 1 WHERE id = 1 RETURNING count")
        .fetch_one(&pool).await.map_err(db_error)?;
    Ok(Json(json!({"visits": count})))
}
#[tokio::main]
async fn main() {
    let pool = database().await;
    let app = Router::new().route("/visit", post(visit)).layer(middleware::from_fn(maintenance)).with_state(pool);
    serve(app, 9).await;
}
