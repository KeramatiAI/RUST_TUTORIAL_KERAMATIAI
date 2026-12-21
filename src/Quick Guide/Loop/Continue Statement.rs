// Continue Statement
// The continue statement skips the subsequent statements in the current iteration and takes the control back to the beginning of the loop. Unlike the break statement, the continue does not exit the loop. It terminates the current iteration and starts the subsequent iteration.
//
// Example
// An example of the continue statement is given below.

fn main() {

    let mut count = 0;

    for num in 0..21 {
        if num % 2==0 {
            continue;
        }
        count+=1;
    }
    println! (" The count of odd values between 0 and 20 is: {} ",count);
    //outputs 10
}
// Output
// The above example displays the number of even values between 0 and 20. The loop exits the current iteration if the number is even. This is achieved using the continue statement.
//
// The count of odd values between 0 and 20 is: 10