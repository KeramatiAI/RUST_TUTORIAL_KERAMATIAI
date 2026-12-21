// Illustration: Type Casting
// The following example illustrates converting a number to a string object −
//
// main.rs
fn main(){
    let number = 2020;
    let number_as_string = number.to_string();

    // convert number to string
    println!("{}",number_as_string);
    println!("{}",number_as_string=="2020");
}
// Output
// The Output will be as given below −
//
// 2020
// true