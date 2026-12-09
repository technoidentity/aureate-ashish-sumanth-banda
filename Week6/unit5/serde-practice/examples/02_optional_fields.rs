use serde::Deserialize;
#[derive(Debug,Deserialize)]
struct Order{
    item:String,
    quantity: u32,
    instructions:Option<String>,
}
fn main(){
    let incoming_json = r#"{
        "item":"Biryani",
        "quantity": 2,
        "instructions":"call on arrival"
    }"#;
    let result = serde_json::from_str::<Order>(incoming_json);
    match result{
        Ok(order)=>{
            println!("item:{}",order.item);
            println!("quantity: {}",order.quantity);
            println!("instructions: {:?}",order.instructions);
        }
        Err(error)=>{
            println!("Could not read order: {}",error);
        }

    }
}