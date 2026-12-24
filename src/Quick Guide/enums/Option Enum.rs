// Option Enum
// Option is a predefined enum in the Rust standard library. This enum has two values − Some(data) and None.
//
// Syntax
/*
enum Option<T> {
    Some(T),      //used to return a value
     None          // used to return null, as Rust doesn't support
 the null keyword
 }
*/
// Here, the type T represents value of any type.
//
// Rust does not support the null keyword. The value None, in the enumOption, can be used by a function to return a null value. If there is data to return, the function can return Some(data).
//
// Let us understand this with an example −
//
// The program defines a function is_even(), with a return type Option. The function verifies if the value passed is an even number. If the input is even, then a value true is returned, else the function returns None.
//
// main.rs
fn main() {
    let result = is_even(3);
    println!("{:?}",result);
    println!("{:?}",is_even(30));
}
fn is_even(no:i32)->Option<bool> {
    if no%2 == 0 {
        Some(true)
    } else {
        None
    }
}
// Output
// None
// Some(true)