use axum::{
    routing::get,
    Router,
};
use tokio::time::{sleep, Duration};
async fn hello() -> &'static str {
    "Hello"
}
async fn create_listener() -> tokio::net::TcpListener {
    println!(
        "Listener setup waiting on thread {:?}",
        std::thread::current().id()
    );
    sleep(Duration::from_secs(3)).await;
    println!(
        "Listener setup resumed on thread {:?}",
        std::thread::current().id()
    );
    tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap()
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    tokio::spawn(async {
        for number in 1..=5 {
            println!(
                "Background task {number} using thread {:?}",
                std::thread::current().id()
            );

            sleep(Duration::from_millis(500)).await;
        }
    });
    let router = Router::new()
        .route("/hello", get(hello));
    let listener = create_listener().await;
    println!("Listener ready");
    axum::serve(listener, router)
        .await
        .unwrap();
}