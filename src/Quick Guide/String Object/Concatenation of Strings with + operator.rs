// Concatenation of Strings with + operator
// A string value can be appended to another string. This is called concatenation or interpolation. The result of string concatenation is a new string object. The + operator internally uses an add method. The syntax of the add function takes two parameters. The first parameter is self the string object itself and the second parameter is a reference of the second string object. This is shown below −
//
// //add function
// add(self,&str)->String {
// // returns a String object
// }
//
// Illustration: String Concatenation
// main.rs
fn main(){
    let n1 = "Tutorials".to_string();
    let n2 = "Point".to_string();

    let n3 = n1 + &n2; // n2 reference is passed
    println!("{}",n3);
}
// Output
// The Output will be as given below −
//
// TutorialsPoint