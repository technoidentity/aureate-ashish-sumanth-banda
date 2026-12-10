use tokio::time::{sleep, Duration};

async fn process_payment(order_id: u64) {
    println!("processing order {order_id}");

    sleep(Duration::from_secs(2)).await;

    println!("payment completed");
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let payment = process_payment(20);

    println!("future created");

    drop(payment);

    println!("back in main");
}