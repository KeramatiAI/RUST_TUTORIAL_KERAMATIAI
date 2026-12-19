// Mutable
// Variables are immutable by default. Prefix the variable name with mut keyword to make it mutable. The value of a mutable variable can be changed.
//
// The syntax for declaring a mutable variable is as shown below −
//
// let mut variable_name = value;
// let mut variable_name:dataType = value;
// Let us understand this with an example −
//
// main.rs
fn main() {
    let mut fees:i32 = 25_000;
    println!("fees is {} ",fees);
    fees = 35_000;
    println!("fees changed is {}",fees);
}
// Output
// The output of the snippet is given below −
//
// fees is 25000
// fees changed is 35000