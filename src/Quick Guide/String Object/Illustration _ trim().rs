// Illustration: trim()
// The trim() function removes leading and trailing spaces in a string. NOTE that this function will not remove the inline spaces.
//
// main.rs
fn main() {
    let fullname = " Tutorials Point \r\n";
    println!("Before trim ");
    println!("length is {}",fullname.len());
    println!();
    println!("After trim ");
    println!("length is {}",fullname.trim().len());
}
// Output
// The above program generates the following output −
//
// Before trim
// length is 24
//
// After trim
// length is 15