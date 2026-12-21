// if else statement
// An if can be followed by an optional else block. The else block will execute if the Boolean expression tested by the if statement evaluates to false.
//
// Syntax
// if boolean_expression {
// // statement(s) will execute if the boolean expression is true
// } else {
// // statement(s) will execute if the boolean expression is false
// }
// FlowChart
// FlowChart
// The if block guards the conditional expression. The block associated with the if statement is executed if the Boolean expression evaluates to true.
//
// The if block may be followed by an optional else statement. The instruction block associated with the else block is executed if the expression evaluates to false.
//
// Example - Simple if else statement
fn main() {
    let num = 12;
    if num % 2==0 {
        println!("Even");
    } else {
        println!("Odd");
    }
}
// Output
// The above example prints whether the value in a variable is even or odd. The if block checks the divisibility of the value by 2 to determine the same. Here is the output of the above code −
//
// Even