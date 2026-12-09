struct MyBox<T>(T);

impl<T> MyBox<T>{
    fn new(value:T)->MyBox<T>{
        MyBox(value)
    }
}

use std::ops::Deref;
impl<T> Deref for MyBox<T>{
    type Target = T;

    fn deref(&self)->&Self::Target{
        &self.0
    }
}
use std::ops::DerefMut;
impl<T> DerefMut for MyBox<T>{
    fn deref_mut(&mut self)-> &mut Self::Target{
        &mut self.0
    }
}

fn hello(name:&str){
    println!("Hello,{name}!");
}

fn set_to_30(value:&mut i32){
    *value = 30;
}

fn read_number(value:&i32)->i32{
    *value
}

fn main(){
    let x = 12;
    let r = &x;
    let c:i32 = *r;
    println!("c={c}");
    let boxed = Box::new(30);
    let number: i32 = *boxed;
    println!("number = {number} ");
    let custom = MyBox::new(40);
//    println!("custom = {}",custom.0);
    println!("custom = {}", *custom);
    let m = MyBox::new(String::from("Rust"));
    hello(&m);
    let mut editable = MyBox::new(10);
    *editable = 20;
    println!("editable = {}",*editable);
    set_to_30(&mut editable);
    println!("editable now ={}",*editable);
    println!("read with &:{}",read_number(&editable));
    println!("read with &mut : {}",read_number(&mut editable));
}