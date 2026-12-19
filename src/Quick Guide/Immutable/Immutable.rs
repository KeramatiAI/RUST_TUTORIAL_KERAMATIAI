// Immutable
// By default, variables are immutable − read only in Rust. In other words, the variable's value cannot be changed once a value is bound to a variable name.
//
// Let us understand this with an example.
//
// main.rs
fn main() {
    let fees = 25_000;
    println!("fees is {} ",fees);
    fees = 35_000;
    println!("fees changed is {}",fees);
}
// The output will be as shown below −
//
// error[E0384]: cannot assign twice to immutable variable `fees`
// --> main.rs:4:4
// |
// 2 |    let fees = 25_000;
// |        ----
// |        |
// |        first assignment to `fees`
// |        help: make this binding mutable: `mut fees`
// 3 |    println!("fees is {} ",fees);
// 4 |    fees = 35_000;
// |    ^^^^^^^^^^^^^ cannot assign twice to immutable variable
//
// error: aborting due to previous error
// The error message indicates the cause of the error you cannot assign values twice to immutable variable fees. This is one of the many ways Rust allows programmers to write code and takes advantage of the safety and easy concurrency.