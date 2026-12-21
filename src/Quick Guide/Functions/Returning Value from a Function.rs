// Returning Value from a Function
// Functions may also return a value along with control, back to the caller. Such functions are called returning functions.
//
// Syntax
// Either of the following syntax can be used to define a function with return type.
//
// With return statement
// // Syntax1
// fn function_name() -> return_type {
//     //statements
//     return value;
// }
// Shorthand syntax without return statement
// //Syntax2
// fn function_name() -> return_type {
//     value //no semicolon means this value is returned
// }
// Example
fn main(){
    println!("pi value is {}",get_pi());
}
fn get_pi()->f64 {
    22.0/7.0
}
// Output
// pi value is 3.142857142857143