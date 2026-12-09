use axum::{http::StatusCode, routing::post, Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct QuoteRequest {
    quantity: u32,
}

#[derive(Serialize)]
struct QuoteResponse {
    item: String,
    quantity: u32,
    total_rupees: u64,
}

async fn quote_order(
    Json(request): Json<QuoteRequest>,
) -> Result<Json<QuoteResponse>, (StatusCode, &'static str)> {
    if request.quantity == 0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Quantity must be at least 1",
        ));
    }

    let quote = QuoteResponse {
        item: String::from("Biryani"),
        quantity: request.quantity,
        total_rupees: u64::from(request.quantity) * 250,
    };

    Ok(Json(quote))
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Router::new()
        .route("/order-quotes", post(quote_order));

    let listener =
        tokio::net::TcpListener::bind("127.0.0.1:3000").await?;

    println!("Server listening at http://127.0.0.1:3000");

    axum::serve(listener, app).await?;

    Ok(())
}