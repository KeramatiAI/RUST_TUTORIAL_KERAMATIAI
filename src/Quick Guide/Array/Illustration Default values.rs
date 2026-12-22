// Illustration: Default values
// The following example creates an array and initializes all its elements with a default value of -1.

fn main() {
    let arr:[i32;4] = [-1;4];
    println!("array is {:?}",arr);
    println!("array size is :{}",arr.len());
}
// Output
// array is [-1, -1, -1, -1]
// array size is :4