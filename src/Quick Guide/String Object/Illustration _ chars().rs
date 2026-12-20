// Illustration: chars()
// Individual characters in a string can be accessed using the chars method. Let us consider an example to understand this.
//
// main.rs
fn main(){
    let n1 = "Tutorials".to_string();

    for n in n1.chars(){
        println!("{}",n);
    }
}
// Output
// T
// u
// t
// o
// r
// i
// a
// l
// s