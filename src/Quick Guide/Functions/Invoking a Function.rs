// Invoking a Function
// A function must be called so as to execute it. This process is termed as function invocation. Values for parameters should be passed when a function is invoked. The function that invokes another function is called the caller function.
//
// Syntax
// function_name(val1,val2,valN)
// Example: Invoking a Function
// fn main(){
//     //calling a function
//     fn_hello();
// }
// Here, the main() is the caller function.

// Example
// The following example defines a function fn_hello(). The function prints a message to the console. The main() function invokes the fn_hello() function.

fn main(){
    //calling a function
    fn_hello();
}
//Defining a function
fn fn_hello(){
    println!("hello from function fn_hello ");
}
// Output
// hello from function fn_hello