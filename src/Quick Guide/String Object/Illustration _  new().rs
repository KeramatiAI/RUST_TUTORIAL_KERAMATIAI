// Illustration: new()
// An empty string object is created using the new() method and its value is set to hello.
//
// main.rs
fn main(){
    let mut z = String::new();
    z.push_str("hello");
    println!("{}",z);
}
// Output
// The above program generates the following output −
//
// hello