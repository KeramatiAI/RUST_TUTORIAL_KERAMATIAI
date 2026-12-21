// Nested If
// The elseif ladder is useful to test multiple conditions. The syntax is as shown below −
//
// Syntax
// if boolean_expression1 {
// //statements if the expression1 evaluates to true
// } else if boolean_expression2 {
// //statements if the expression2 evaluates to true
// } else {
// //statements if both expression1 and expression2 result to false
// }
// When using if else if and else statements, there are a few points to keep in mind.
//
// An if can have zero or one else's and it must come after any else..if.
//
// An if can have zero to many else..if and they must come before the else.
//
// Once an else..if succeeds, none of the remaining else..if or else will be tested.
//
// Example: else if ladder
fn main() {
    let num = 2 ;
    if num > 0 {
        println!("{} is positive",num);
    } else if num < 0 {
        println!("{} is negative",num);
    } else {
        println!("{} is neither positive nor negative",num) ;
    }
}
// The snippet displays whether the value is positive, negative or zero.
//
// Output
// 2 is positive