use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize)]
struct Order {
    item: String,
    quantity: u32,
}
fn main() -> Result<(), serde_json::Error> {
    let incoming_json = r#"{
        "item": "Biryani",
        "quantity": "2,
    }"#;
    let order: Order = serde_json::from_str(incoming_json)?;
    println!("Rust struct: {:?}", order);
    println!("Item: {}", order.item);
    println!("Total: ₹{}", order.quantity * 250);
    let outgoing_json = serde_json::to_string(&order)?;
    println!("Outgoing JSON: {}", outgoing_json);
    Ok(())
}