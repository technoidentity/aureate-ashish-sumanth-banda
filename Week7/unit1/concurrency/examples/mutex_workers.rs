fn main(){
    let shared_counter = std::rc::Rc::new(std::sync::Mutex::new(0));

    for _ in 0..2 {
        let worker_counter = std::rc::Rc::clone(&shared_counter);

        std::thread::spawn(move|| {
            let mut guard = worker_counter.lock().unwrap();
            *guard += 1;
        });
    }
}