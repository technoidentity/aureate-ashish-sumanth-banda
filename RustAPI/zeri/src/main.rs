use axum::{
    extract::{Path, Query},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Clone)]
struct Task {
    id: u32,
    title: String,
    done: bool,
}

#[derive(Deserialize)]
struct CreateTask {
    title: String,
}

fn seed_tasks() -> Vec<Task> {
    vec![
        Task { id: 1, title: "learn axum".to_string(), done: false },
        Task { id: 2, title: "learn axum 2".to_string(), done: false },
        Task { id: 3, title: "learn axum 3".to_string(), done: false },
        Task { id: 4, title: "learn axum 4".to_string(), done: false },
    ]
}

#[tokio::main]
async fn main() {
    let router = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/tasks", get(list_tasks).post(create_task))
        .route("/tasks/{id}", get(get_task));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("task r running on 127.0.0.1:3000");
    axum::serve(listener, router).await.unwrap();
}

async fn root() -> &'static str {
    "whats up"
}

async fn health() -> &'static str {
    "ok"
}

async fn list_tasks() -> Json<Vec<Task>> {
    Json(seed_tasks())
}

async fn create_task(Json(payload):Json<CreateTask>) -> (StatusCode,Json<Task>) {
    let task = Task{
        id:99,
        title: payload.title,
        done: false,
    };
    (StatusCode::CREATED,Json(task))
}

async fn get_task(Path(id): Path<u32>) -> Result<Json<Task>,StatusCode> {
    let tasks = seed_tasks();
    tasks
        .into_iter()
        .find(|t|t.id == id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}