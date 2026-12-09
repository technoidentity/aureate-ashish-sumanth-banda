use std::cell::RefCell;

struct Counter{
    count: RefCell<i32>,
}
impl Counter{
    fn increment(&self){
        *self.count.borrow_mut() += 1;
    }

}

fn main(){
    let counter = Counter{
        count:RefCell::new(0),
    };
    counter.increment();
    counter.increment();
    println!("count:{}",counter.count.borrow());
}