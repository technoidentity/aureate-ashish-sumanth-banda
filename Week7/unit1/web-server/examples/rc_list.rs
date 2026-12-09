use std::rc::Rc;

#[derive(Debug)]

enum List{
    End,
    Node(i32,Rc<List>),
}
fn main() {
    let a = Rc::new(List::Node(
        5,
        Rc::new(List::Node(10, Rc::new(List::End))),
    ));
    println!("after a: {}", Rc::strong_count(&a));
    let b = List::Node(3, Rc::clone(&a));
    println!("after b: {}", Rc::strong_count(&a));
    {
        let c = List::Node(4, Rc::clone(&a));
        println!("after c: {}", Rc::strong_count(&a));
        println!("c: {c:?}");
    }
    println!("after c's scope: {}", Rc::strong_count(&a));
    println!("b: {b:?}");
    drop(b);
    println!("after dropping b: {}",Rc::strong_count(&a));
    drop(a);
    println!("a has been dropped");
}