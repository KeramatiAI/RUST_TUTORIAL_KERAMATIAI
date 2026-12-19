// Box
// The Box smart pointer also called a box allows you to store data on the heap rather than the stack. The stack contains the pointer to the heap data. A Box does not have performance overhead, other than storing their data on the heap.
//
// Let us see how to use a box to store an i32 value on the heap.
//
// main.rs
fn main() {
    let var_i32 = 5;
    //stack
    let b = Box::new(var_i32);
    //heap
    println!("b = {}", b);
}
// Output
// b = 5