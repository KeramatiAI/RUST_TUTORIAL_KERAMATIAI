// Match Statement
// The match statement checks if a current value is matching from a list of values, this is very much similar to the switch statement in C language. In the first place, notice that the expression following the match keyword does not have to be enclosed in parentheses.
//
// The syntax is as shown below.
//
// let expressionResult = match variable_expression {
// constant_expr1 => {
// //statements;
// },
// constant_expr2 => {
// //statements;
// },
// _ => {
// //default
// }
// };
// In the example given below, state_code is matched with a list of values MH, KL, KA, GA − if any match is found, a string value is returned to variable state. If no match is found, the default case _ matches and value Unkown is returned.
//
// main.rs
fn main(){
    let state_code = "MH";
    let state = match state_code {
        "MH" => {println!("Found match for MH"); "Maharashtra"},
        "KL" => "Kerala",
        "KA" => "Karnadaka",
        "GA" => "Goa",
        _ => "Unknown"
    };
    println!("State name is {}",state);
}
// Output
// Found match for MH
// State name is Maharashtra