// What is a macro?
// Rust provides a powerful macro system that allows meta-programming. As you have seen in the previous example, macros look like functions, except that their name ends with a bang(!), but instead of generating a function call, macros are expanded into source code that gets compiled with the rest of the program. Therefore, they provide more runtime features to a program unlike functions. Macros are an extended version of functions.
//
// Using the println! Macro - Syntax
println!(); // prints just a newline
println!("hello ");//prints hello
println!("format {} arguments", "some"); //prints format some arguments
// Comments in Rust
// Comments are a way to improve the readability of a program. Comments can be used to include additional information about a program like author of the code, hints about a function/ construct, etc. The compiler ignores comments.
//
// Rust supports the following types of comments −
//
// Single-line comments ( // ) − Any text between a // and the end of a line is treated as a comment
//
// Multi-line comments (/* */) These comments may span multiple lines.
//
// Example
// //this is single line comment
//
// /* This is a
//    Multi-line comment
// */