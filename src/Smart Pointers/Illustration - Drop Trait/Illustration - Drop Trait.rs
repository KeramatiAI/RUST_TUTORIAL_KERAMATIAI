// Illustration - Drop Trait
// The Drop trait contains the drop() method. This method is called when a structure that implemented this trait goes out of scope. In some languages, the programmer must call code to free memory or resources every time they finish using an instance of a smart pointer. In Rust, you can achieve automatic memory deallocation using Drop trait.

use std::ops::Deref;

struct MyBox<T>(T);
impl<T> MyBox<T> {
    fn new(x:T)->MyBox<T>{
        MyBox(x)
    }
}
impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T> Drop for MyBox<T>{
    fn drop(&mut self){
        println!("dropping MyBox object from memory ");
    }
}
fn main() {
    let x = 50;
    MyBox::new(x);
    MyBox::new("Hello");
}
// Output
// In the above example, the drop method will be called twice as we are creating two objects in the heap.
//
// dropping MyBox object from memory
// dropping MyBox object from memory