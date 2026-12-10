use std::time::{Duration, Instant};

fn main() {
    tracing_subscriber::fmt().json().init();
    let request_id = "req-17";
    let span = tracing::info_span!(
        "checkout",
        request_id = request_id
    );
    let guard = span.enter();
    let start = Instant::now();

    std::thread::sleep(Duration::from_millis(120));
    let duration_ms = start.elapsed().as_millis() as u64;
    
    drop(guard);

    tracing::info!(
        outcome = "success",
        duration_ms = duration_ms,
        "payment completed"
    );

}