// Pass by Reference
// When you pass parameters by reference, unlike value parameters, a new storage location is not created for these parameters. The reference parameters represent the same memory location as the actual parameters that are supplied to the method. Parameter values can be passed by reference by prefixing the variable name with an & .
//
// In the example given below, we have a variable no, which is initially 5. A reference to the variable no is passed to the mutate_no_to_zero() function. The function operates on the original variable. After the function call, when control returns back to main method, the value of the original variable will be the zero.

fn main() {
    let mut no:i32 = 5;
    mutate_no_to_zero(&mut no);
    println!("The value of no is:{}",no);
}
fn mutate_no_to_zero(param_no:&mut i32){
    *param_no = 0; //de reference
}
// Output
// The * operator is used to access value stored in the memory location that the variable param_no points to. This is also known as dereferencing.
//
// The output will be −
//
// The value of no is 0.