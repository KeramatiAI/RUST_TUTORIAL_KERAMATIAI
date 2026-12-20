// Illustration: as_str()
// The as_str() function extracts a string slice containing the entire string.
//
// main.rs
fn main() {
    let example_string = String::from("example_string");
    print_literal(example_string.as_str());
}
fn print_literal(data:&str ){
    println!("displaying string literal {}",data);
}
// Output
// The above program generates the following output −
//
// displaying string literal example_string