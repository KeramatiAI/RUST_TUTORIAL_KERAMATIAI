// Illustration: push_str()
// The push_str() function appends a given string slice onto the end of a String.
//
// main.rs
fn main(){
    let mut company = "Tutorials".to_string();
    company.push_str(" Point");
    println!("{}",company);
}
// Output
// The above program generates the following output −
//
// Tutorials Point