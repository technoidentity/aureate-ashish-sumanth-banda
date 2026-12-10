let request_id = "req-17";
let span = tracing::info_span!(
    "checkout",
    request_id = request_id
);
let guard = span.enter();
let start = Instant::now();
let duration_ms = start.elapsed().as_millis() as u64;

tracing::info!(
    outcome = "success",
    duration_ms = duration_ms,
    "payment completed"
);
drop(gaurd);























async fn process_payment(order_id: u64) {
    println!("processing order {order_id}");

    tokio::time::sleep(
        std::time::Duration::from_secs(2)
    ).await;

    println!("payment completed");
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let payment = process_payment(20);

    println!("future created");
    payment.await;
    println!("back in main");
}