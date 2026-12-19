// Shadowing of Variables and Constants
// Rust allows programmers to declare variables with the same name. In such a case, the new variable overrides the previous variable.
//
// Let us understand this with an example.
//
// main.rs
fn main() {
    let salary = 100.00;
    let salary = 1.50 ;
    // reads first salary
    println!("The value of salary is :{}",salary);
}
// The above code declares two variables by the name salary. The first declaration is assigned a 100.00 while the second declaration is assigned value 1.50. The second variable shadows or hides the first variable while displaying output.
//
// Output
// Result of execution of above code is as follow −
//
// The value of salary is :1.5