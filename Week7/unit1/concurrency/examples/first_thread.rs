fn main() {
    println!("main: before");
    let job = String::from("report-7");
    let handle = std::thread::spawn(move|| {
        println!("worker processing {job}");
    });
    handle.join().unwrap();
    println!("main: after spawn");

}
