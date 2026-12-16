// Illustration: Generic Collection
// The following example declares a vector that can store only integers.

fn main(){
    let mut vector_integer: Vec<i32> = vec![20,30];
    vector_integer.push(40);
    println!("{:?}",vector_integer);
}
// Output
// [20, 30, 40]
// Consider the following snippet −