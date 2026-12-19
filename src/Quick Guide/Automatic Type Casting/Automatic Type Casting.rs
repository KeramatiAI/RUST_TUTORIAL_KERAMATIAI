// Automatic Type Casting
// Automatic type casting is not allowed in Rust. Consider the following code snippet. An integer value is assigned to the float variable interest.

fn main() {
    let interest:f32 = 8;   // integer assigned to float variable
    println!("interest is {}",interest);
}
// Output
// The compiler throws a mismatched types error as given below.
//
// Compilation Error:
// error[E0308]: mismatched types
// --> main.rs:2:23
// |
// 2 |    let interest:f32 = 8;   // integer assigned to float variable
// |                       ^
// |                       |
// |                       expected f32, found integer
// |                       help: use a float literal: `8.0`
// |
// = note: expected type `f32`
// found type `{integer}`
//
// error: aborting due to previous error
