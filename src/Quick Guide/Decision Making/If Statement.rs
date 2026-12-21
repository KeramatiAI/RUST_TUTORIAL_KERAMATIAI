// If Statement
// The ifelse construct evaluates a condition before a block of code is executed.
//
// Syntax
// if boolean_expression {
// // statement(s) will execute if the boolean expression is true
// }
// Example - Using If Statement
// If the Boolean expression evaluates to true, then the block of code inside the if statement will be executed. If the Boolean expression evaluates to false, then the first set of code after the end of the if statement (after the closing curly brace) will be executed.
//
// main.rs
fn main(){
    let num:i32 = 5;
    if num > 0 {
        println!("number is positive");
    }
}
// The above example will print number is positive as the condition specified by the if block is true.
//
// Output
// number is positive