// Array Declaration and Constants
// Let us consider an example given below to understand array declaration and constants.

fn main() {
    let N: usize = 20;
    let arr = [0; N]; //Error: non-constant used with constant
    print!("{}",arr[10])
}
// The compiler will result in an exception. This is because an array's length must be known at compile time. Here, the value of the variable "N" will be determined at runtime. In other words, variables cannot be used to define the size of an array.
//
// Output
// error[E0435]: attempt to use a non-constant value in a constant
// --> main.rs:3:18
// |
// 3 |    let arr = [0; N]; //Error: non-constant used with constant
// |                  ^ non-constant value
//
// error: aborting due to previous error
// However, the following program is valid −

fn main() {
    const N: usize = 20;
    // pointer sized
    let arr = [0; N];

    print!("{}",arr[10])
}
// The value of an identifier prefixed with the const keyword is defined at compile time and cannot be changed at runtime. usize is pointer-sized, thus its actual size depends on the architecture you are compiling your program for.
//
// Output
// 0