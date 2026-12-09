use std::rc::Rc;

fn main() {
    let a = Rc::new(10);
    let weak = Rc::downgrade(&a);

    println!("owners: {}", Rc::strong_count(&a));
    println!("before drop: {:?}", weak.upgrade());

    drop(a);

    println!("after drop: {:?}", weak.upgrade());
}