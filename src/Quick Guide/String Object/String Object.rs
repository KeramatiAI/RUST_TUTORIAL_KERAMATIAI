// tring Object
// The String object type is provided in Standard Library. Unlike string literal, the string object type is not a part of the core language. It is defined as public structure in standard library pub struct String. String is a growable collection. It is mutable and UTF-8 encoded type. The String object type can be used to represent string values that are provided at runtime. String object is allocated in the heap.
//
// Syntax
// To create a String object, we can use any of the following syntax −
//
// String::new()
// The above syntax creates an empty string
//
// String::from()
// This creates a string with some default value passed as parameter to the from() method.
//
// The following example illustrates the use of a String object.
//
// main.rs
fn main(){
    let empty_string = String::new();
    println!("length is {}",empty_string.len());

    let content_string = String::from("TutorialsPoint");
    println!("length is {}",content_string.len());
}
// The above example creates two strings − an empty string object using the new method and a string object from string literal using the from method.
//
// Output
// The output is as shown below −
//
// length is 0
// length is 14