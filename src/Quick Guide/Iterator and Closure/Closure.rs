// Closure
// Closure refers to a function within another function. These are anonymous functions functions without a name. Closure can be used to assign a function to a variable. This allows a program to pass a function as a parameter to other functions. Closure is also known as an inline function. Variables in the outer function can be accessed by inline functions.
//
// Syntax: Defining a Closure
// A closure definition may optionally have parameters. Parameters are enclosed within two vertical bars.
//
// let closure_function = |parameter| {
// //logic
// }
// The syntax invoking a Closure implements Fn traits. So, it can be invoked with () syntax.
//
// closure_function(parameter);    //invoking
