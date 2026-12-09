fn main(){
    let (tx,rx) = std::sync::mpsc::channel::<String>();
    let tx2 = tx.clone();
    std::thread::spawn(move||{
        let result = String::from("report finished");
        tx.send(result).unwrap();
        tx.send(String::from("report archived")).unwrap();
    });
    std::thread::spawn(move||{
        tx2.send(String::from("backup finished")).unwrap();
    });

    for received in rx{
        println!("main received:{received}");
    }
}