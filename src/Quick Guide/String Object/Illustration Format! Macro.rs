// Illustration: Format! Macro
// Another way to add to String objects together is using a macro function called format. The use of Format! is as shown below.
//
// main.rs
fn main(){
    let n1 = "Tutorials".to_string();
    let n2 = "Point".to_string();
    let n3 = format!("{} {}",n1,n2);
    println!("{}",n3);
}
// Output
// The Output will be as given below −
//
// Tutorials Point