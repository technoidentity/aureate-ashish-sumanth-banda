use axum::{http::StatusCode, response::{IntoResponse, Response}, Json, Router};
use serde_json::json;
use sqlx::{postgres::PgPoolOptions, PgPool};

pub type ApiResult<T> = Result<T, Failure>;

pub struct Failure(pub StatusCode, pub &'static str);

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (self.0, Json(json!({"error": self.1}))).into_response()
    }
}

impl From<sqlx::Error> for Failure {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(%error, "database operation failed");
        Self(StatusCode::INTERNAL_SERVER_ERROR, "database operation failed")
    }
}

pub async fn database() -> PgPool {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is required");
    PgPoolOptions::new().max_connections(5).connect(&url).await.expect("database connection failed")
}

pub async fn serve(app: Router) {
    let _ = tracing_subscriber::fmt().with_writer(std::io::stderr).try_init();
    let address = std::env::var("API_ADDRESS").expect("API_ADDRESS is required");
    let listener = tokio::net::TcpListener::bind(address).await.expect("bind failed");
    axum::serve(listener, app).await.expect("server failed");
}
