// Rust supports variables with different data types while shadowing.
//
// Consider the following example.
//
// The code declares two variables by the name uname. The first declaration is assigned a string value, whereas the second declaration is assigned an integer. The len function returns the total number of characters in a string value.
//
// main.rs
fn main() {
    let uname = "Mohtashim";
    let uname = uname.len();
    println!("name changed to integer : {}",uname);
}
// Output
// Result of execution of above code is as follow −
//
// name changed to integer: 9