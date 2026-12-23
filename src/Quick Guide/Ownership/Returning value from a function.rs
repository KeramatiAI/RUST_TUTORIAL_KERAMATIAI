// Returning value from a function
// Ownership passed to the function will be invalidated as function execution completes. One work around for this is let the function return the owned object back to the caller.

fn main(){
    let v = vec![1,2,3];       // vector v owns the object in heap
    let v2 = v;                // moves ownership to v2
    let v2_return = display(v2);
    println!("In main {:?}",v2_return);
}
fn display(v:Vec<i32>)->Vec<i32> {
    // returning same vector
    println!("inside display {:?}",v);
}
// Output
// error[E0308]: mismatched types
// --> main.rs:7:25
// |
// 7 | fn display(v:Vec<i32>)->Vec<i32> {
//     |    -------              ^^^^^^^^ expected struct `std::vec::Vec`, found ()
//         |    |
//     |    implicitly returns `()` as its body has no tail or `return` expression
//         |
//         = note: expected type `std::vec::Vec<i32>`
//     found type `()`
//
//     error: aborting due to previous error