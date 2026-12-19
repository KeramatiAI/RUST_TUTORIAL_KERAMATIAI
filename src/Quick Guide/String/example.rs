// String literals are static by default. This means that string literals are guaranteed to be valid for the duration of the entire program. We can also explicitly specify the variable as static as shown below −
//
// main.rs
fn main() {
    let company:&'static str = "TutorialsPoint";
    let location:&'static str = "Hyderabad";
    println!("company is : {} location :{}",company,location);
}
// Output
// The above program will generate the following output −
//
// company is : TutorialsPoint location :Hyderabad