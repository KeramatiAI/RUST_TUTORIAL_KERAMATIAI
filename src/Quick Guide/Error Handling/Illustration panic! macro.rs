// Illustration: panic! macro
// fn main() {
//     let a = [10,20,30];
//     a[10]; //invokes a panic since index 10 cannot be reached
// }
// Output is as shown below −
//
// warning: this expression will panic at run-time
// --> main.rs:4:4
// |
// 4 | a[10];
// | ^^^^^ index out of bounds: the len is 3 but the index is 10
//
// $main
// thread 'main' panicked at 'index out of bounds: the len
// is 3 but the index is 10', main.rs:4
// note: Run with `RUST_BACKTRACE=1` for a backtrace.
// A program can invoke the panic! macro if business rules are violated as shown in the example below −
//
// fn main() {
//     let no = 13;
//     //try with odd and even
//     if no%2 == 0 {
//         println!("Thank you , number is even");
//     } else {
//         panic!("NOT_AN_EVEN");
//     }
//     println!("End of main");
// }
// The above example returns an error if the value assigned to the variable is odd.
//
// Output
// thread 'main' panicked at 'NOT_AN_EVEN', main.rs:9
// note: Run with `RUST_BACKTRACE=1` for a backtrace.