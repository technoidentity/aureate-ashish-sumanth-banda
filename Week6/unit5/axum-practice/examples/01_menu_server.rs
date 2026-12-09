use axum::{routing::get,Json,Router};
use serde::Serialize;
#[derive(Serialize)]
struct MenuItem{
    name: String,
    price_rupees: u32,
}
async fn health()-> &'static str{
    "Server is running"
}
async fn menu()-> Json<MenuItem>{
    let item = MenuItem{
        name:String::from("Biryani"),
        price_rupees: 250,
    };
    Json(item)
}
#[tokio::main]
async fn main() -> Result<(),std::io::Error>{
    let app = Router::new()
        .route("/health",get(health))
        .route("/menu",get(menu));
    let listener = 
        tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Server listening at http:/127.0.0.1:3000");
    axum::serve(listener,app).await?;
    Ok(())
}