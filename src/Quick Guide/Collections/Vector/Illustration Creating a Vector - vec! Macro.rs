// Illustration: Creating a Vector - vec! Macro
// The following code creates a vector using the vec! macro. The data type of the vector is inferred the first value that is assigned to it.

fn main() {
    let v = vec![1,2,3];
    println!("{:?}",v);
}
// Output
// [1, 2, 3]
// As mentioned earlier, a vector can only contain values of the same data type. The following snippet will throw a error[E0308]: mismatched types error.

fn main() {
    let v = vec![1,2,3,"hello"];
    println!("{:?}",v);
}
// Output
// error[E0308]: mismatched types
// --> main.rs:2:23
// |
// 2 |    let v = vec![1,2,3,"hello"];
// |                       ^^^^^^^ expected integer, found reference
// |
// = note: expected type `{integer}`
// found type `&'static str`