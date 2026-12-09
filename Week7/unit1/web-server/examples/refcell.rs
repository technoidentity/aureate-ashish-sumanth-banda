use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let a = Rc::new(RefCell::new(5));
    let b = Rc::clone(&a);
    let c = Rc::clone(&a);

    *b.borrow_mut() += 1;

    println!("a: {}", a.borrow());
    println!("b: {}", b.borrow());
    println!("c: {}", c.borrow());
}