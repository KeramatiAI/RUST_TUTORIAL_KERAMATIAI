// Panic Macro and Unrecoverable Errors
// panic! macro allows a program to terminate immediately and provide feedback to the caller of the program. It should be used when a program reaches an unrecoverable state.

fn main() {
    panic!("Hello");
    println!("End of main"); //unreachable statement
}
// In the above example, the program will terminate immediately when it encounters the panic! macro.
//
// Output
// thread 'main' panicked at 'Hello', main.rs:3