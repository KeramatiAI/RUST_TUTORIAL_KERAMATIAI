// Generic Functions
// The example defines a generic function that displays a parameter passed to it. The parameter can be of any type. The parameters type should implement the Display trait so that its value can be printed by the println! macro.
//
// main.rs
use std::fmt::Display;

fn main(){
    print_pro(10 as u8);
    print_pro(20 as u16);
    print_pro("Hello TutorialsPoint");
}

fn print_pro<T:Display>(t:T){
    println!("Inside print_pro generic function:");
    println!("{}",t);
}
// Output
// Inside print_pro generic function:
// 10
// Inside print_pro generic function:
// 20
// Inside print_pro generic function:
// Hello TutorialsPoint