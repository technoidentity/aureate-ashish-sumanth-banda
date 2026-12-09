async fn health()-> &'static str{
    "200 with OK"
}
async fn kites()->

#[tokio::main] 
async fn main(){
    let router = Router::new()
        .route("/health", get(health));
    let listener = Tokio::net::TcpListener::bind(
        "127.0.0.1:3000"
    )
    let server = 
}