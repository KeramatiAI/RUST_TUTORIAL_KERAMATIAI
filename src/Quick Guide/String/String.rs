// ust - String
// The String data type in Rust can be classified into the following −
//
// String Literal(&str)
//
// String Object(String)
//
// String Literal
// String literals (&str) are used when the value of a string is known at compile time. String literals are a set of characters, which are hardcoded into a variable. For example, let company="Tutorials Point". String literals are found in module std::str. String literals are also known as string slices.
//
// The following example declares two string literals − company and location.
//
// main.rs
fn main() {
    let company:&str="TutorialsPoint";
    let location:&str = "Hyderabad";
    println!("company is : {} location :{}",company,location);
}
// Output
// The above program will generate the following output −
//
// company is : TutorialsPoint location :Hyderabad