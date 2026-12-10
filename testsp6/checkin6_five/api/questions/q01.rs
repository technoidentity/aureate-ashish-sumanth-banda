use std::time::Instant;
use tokio::time::{sleep, Duration};

async fn import_roster(job_id: &str) {
    let started = Instant::now();
    sleep(Duration::from_millis(150)).await;
    tracing::info!("roster imported for {job_id} in {:?}", started.elapsed());
}

async fn heartbeat() {
    println!("scheduler alive");
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    tracing_subscriber::fmt().json().init();
    log::info!("workshop scheduler starting");
    let job_id = std::env::args().nth(1).expect("usage: bin/run-job JOB_ID");
    import_roster(&job_id).await;
    heartbeat().await;
    println!("job finished");
}
