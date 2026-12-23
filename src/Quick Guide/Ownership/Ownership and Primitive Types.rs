// Ownership and Primitive Types
// In case of primitive types, contents from one variable is copied to another. So, there is no ownership move happening. This is because a primitive variable needs less resources than an object. Consider the following example −
//
fn main(){
    let u1 = 10;
    let u2 = u1;  // u1 value copied(not moved) to u2

    println!("u1 = {}",u1);
}
// Output
// u1=10