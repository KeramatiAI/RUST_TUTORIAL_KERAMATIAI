// Illustration - Deref Trait
// The Deref trait, provided by the standard library, requires us to implement one method named deref, that borrows self and returns a reference to the inner data. The following example creates a structure MyBox, which is a generic type. It implements the trait Deref. This trait helps us access heap values wrapped by y using *y.

use std::ops::Deref;
struct MyBox<T>(T);
impl<T> MyBox<T> {
    // Generic structure with static method new
    fn new(x:T)-> MyBox<T> {
        MyBox(x)
    }
}
impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0 //returns data
    }
}
fn main() {
    let x = 5;
    let y = MyBox::new(x);
    // calling static method

    println!("5==x is {}",5==x);
    println!("5==*y is {}",5==*y);
    // dereferencing y
    println!("x==*y is {}",x==*y);
    //dereferencing y
}
// Output
// 5==x is true
// 5==*y is true
// x==*y is true