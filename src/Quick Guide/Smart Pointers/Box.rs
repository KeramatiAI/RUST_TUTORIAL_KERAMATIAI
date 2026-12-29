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
// In order to access a value pointed by a variable, use dereferencing. The * is used as a dereference operator. Let us see how to use dereference with Box.
//
// main.rs
fn main() {
    let x = 5;
    //value type variable
    let y = Box::new(x);
    //y points to a new value 5 in the heap

    println!("{}",5==x);
    println!("{}",5==*y);
    //dereferencing y
}
// The variable x is a value-type with the value 5. So, the expression 5==x will return true. Variable y points to the heap. To access the value in heap, we need to dereference using *y. *y returns value 5. So, the expression 5==*y returns true.
//
// Output
// true
// true