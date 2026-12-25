// Illustration: push()
// Appends an element to the end of a collection.

fn main() {
    let mut v = Vec::new();
    v.push(20);
    v.push(30);
    v.push(40);

    println!("{:?}",v);
}
// Output
// [20, 30, 40]