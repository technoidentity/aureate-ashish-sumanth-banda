struct Tracked(i32);

impl Drop for Tracked{
    fn drop(&mut self){
        println!("dropping {}",self.0);
    }
}
fn main(){
    let first = Tracked(1);
    let second = Tracked(2);
    println!("created {} and {} ", first.0,second.0);
    drop(second);
    println!("after early drop")
}