#[derive(Debug)]
enum List{
    End,
    Node(i32,Box<List>),
}

fn sum(list: &List)-> i32{
    match list{
        List::End => 0,
        List::Node(value,rest)=> *value + sum(rest),
    }
}
fn length(list:&List)->i32{
    match list{
      List::End=>0,
      List::Node(_,rest)=> 1+  length(rest),
    }
}
fn contains(list:&List,target:i32)->bool{
    match list{
        List::End=>false,
        List::Node(value,rest)=> {
            if *value == target{
            true
            }
        else{
            contains(rest,target)
        }
        }
    }
}
fn main(){
    let last = List::Node(20,Box::new(List::End));
    let first = List::Node(10,Box::new(last));
    let head = List::Node(5,Box::new(first));
    let new_head = List::Node(1,Box::new(head));
    println!("{new_head:?}");
    println!("sum:{}",sum(&new_head));
    println!("length{}",length(&new_head));
    println!("{}",contains(&new_head,20));
    println!("{}",contains(&new_head,99));

}
