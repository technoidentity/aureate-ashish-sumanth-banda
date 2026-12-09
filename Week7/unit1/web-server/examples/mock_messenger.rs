
trait Messenger {
    fn send(&self, message: &str);
}

struct Recorder;

impl Messenger for Recorder {
    fn send(&self, message: &str) {
        println!("{message}");
    }
}

fn main() {
    let recorder = Recorder;
    recorder.send("Almost full");
}