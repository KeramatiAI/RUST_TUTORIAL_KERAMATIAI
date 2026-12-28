// Consider the following snippet −
//
// main.rs
fn main() {
    let mut vector_integer: Vec<i32> = vec![20,30];
    vector_integer.push(40);
    vector_integer.push("hello");
    //error[E0308]: mismatched types
    println!("{:?}",vector_integer);
}
// The above example shows that a vector of integer type can only store integer values. So, if we try to push a string value into the collection, the compiler will return an error. Generics make collections more type safe.
//
// Output
// error[E0308]: mismatched types
// --> main.rs:4:24
// |
// 4 |    vector_integer.push("hello");
// |                        ^^^^^^^ expected i32, found reference
// |
// = note: expected type `i32`
// found type `&'static str`