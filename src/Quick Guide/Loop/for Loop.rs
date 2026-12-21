// Definite Loop
// A loop the number of iterations of which is definite/fixed is termed as a definite loop. The for loop is an implementation of a definite loop.
//
// For Loop
// The for loop executes the code block for a specified number of times. It can be used to iterate over a fixed set of values, such as an array. The syntax of the for loop is as given below
//
// Syntax
// for temp_variable in lower_bound..upper_bound {
// //statements
// }
// Example - For loop statement
// An example of a for loop is as shown below

fn main(){
    for x in 1..11{ // 11 is not inclusive
        if x==5 {
            continue;
        }
        println!("x is {}",x);
    }
}
// NOTE: that the variable x is only accessible within the for block.
//
// Output
// x is 1
// x is 2
// x is 3
// x is 4
// x is 6
// x is 7
// x is 8
// x is 9
// x is 10