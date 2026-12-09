fn main(){
    let counter = std::sync::Mutex::new(0);
    {
        let mut guard = counter.lock().unwrap();
        *guard += 1;
    }
    let guard_again = counter.lock().unwrap();

    println!("value: {}",*guard_again);
}