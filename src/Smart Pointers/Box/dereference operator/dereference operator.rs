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