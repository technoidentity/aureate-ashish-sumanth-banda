use axum::{
    extract::{Path, Query},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct MenuItem {
    id: u32,
    name: String,
    price_rupees: u32,
}

#[derive(Deserialize)]
struct MenuFilter {
    max_price: Option<u32>,
}

// Temporary sample data, until we add a database.
fn sample_menu() -> Vec<MenuItem> {
    vec![
        MenuItem {
            id: 1,
            name: String::from("Biryani"),
            price_rupees: 250,
        },
        MenuItem {
            id: 2,
            name: String::from("Dosa"),
            price_rupees: 100,
        },
    ]
}

async fn get_item(
    Path(id): Path<u32>,
) -> Result<Json<MenuItem>, (StatusCode, &'static str)> {
    for item in sample_menu() {
        if item.id == id {
            return Ok(Json(item));
        }
    }

    Err((StatusCode::NOT_FOUND, "Menu item not found"))
}

async fn list_menu(
    Query(filter): Query<MenuFilter>,
) -> Json<Vec<MenuItem>> {
    let mut results = Vec::new();

    for item in sample_menu() {
        let include = match filter.max_price {
            Some(limit) => item.price_rupees <= limit,
            None => true,
        };

        if include {
            results.push(item);
        }
    }

    Json(results)
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Router::new()
        .route("/menu", get(list_menu))
        .route("/menu/{id}", get(get_item));

    let listener =
        tokio::net::TcpListener::bind("127.0.0.1:3000").await?;

    println!("Server listening at http://127.0.0.1:3000");

    axum::serve(listener, app).await?;

    Ok(())
}