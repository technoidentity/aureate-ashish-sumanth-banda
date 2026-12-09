use std::cell::RefCell;

trait Messenger {
    fn send(&self, message: &str);
}

struct Recorder {
    messages: RefCell<Vec<String>>,
}

impl Messenger for Recorder {
    fn send(&self, message: &str) {
    self.messages
        .borrow_mut()
        .push(message.to_string());
    }
}
fn check_usage(messenger: &impl Messenger,used:usize,max:usize){
    if used >= max{
        messenger.send("Full");

    }else if used * 4>= max*3{
        messenger.send("almost full");
    }
}
fn main() {
    let recorder = Recorder {
        messages: RefCell::new(Vec::new()),
    };

    check_usage(&recorder, 9, 10);
    println!("saved: {:?}", recorder.messages.borrow());
}