use academy_api::{database, serve};
use axum::{extract::State, http::StatusCode, response::{IntoResponse, Response}, routing::{get, post}, Json, Router};
use serde::Deserialize;
use serde_json::json;
use sqlx::PgPool;
use utoipa::{OpenApi, ToSchema};

#[derive(Deserialize, ToSchema)]
struct Enrolment { session_id: i64, email: String }

#[utoipa::path(post, path="/enrolments", request_body=Enrolment, responses(
    (status=201, description="Created")
))]
async fn enrol(State(db): State<PgPool>, Json(body): Json<Enrolment>) -> Response {
    let inserted = sqlx::query_scalar::<_,i64>(
        "INSERT INTO enrolments(session_id,email) VALUES($1,$2) RETURNING id"
    ).bind(body.session_id).bind(body.email).fetch_one(&db).await;
    match inserted {
        Ok(id) => (StatusCode::CREATED, Json(json!({"id": id}))).into_response(),
        Err(error) => {
            tracing::error!(%error, "enrolment failed");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"database operation failed"}))).into_response()
        }
    }
}

#[derive(OpenApi)]
#[openapi(paths(enrol), components(schemas(Enrolment)))]
struct ApiDoc;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    serve(Router::new().route("/enrolments", post(enrol))
        .route("/openapi.json", get(|| async { Json(ApiDoc::openapi()) }))
        .with_state(database().await)).await;
}
