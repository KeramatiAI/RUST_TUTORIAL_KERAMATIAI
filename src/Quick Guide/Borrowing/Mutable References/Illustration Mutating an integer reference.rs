// Illustration: Mutating an integer reference
// main.rs
fn add_one(e: &mut i32) {
    *e+= 1;
}
fn main() {
    let mut i = 3;
    add_one(&mut i);
    println!("{}", i);
}
// The main() function declares a mutable integer variable i and passes a mutable reference of i to the add_one(). The add_one() increments the value of the variable i by one.
//
// Output
// 4