// Accessing values from a Vector
// Individual elements in a vector can be accessed using their corresponding index numbers. The following example creates a vector ad prints the value of the first element.

fn main() {
    let mut v = Vec::new();
    v.push(20);
    v.push(30);

    println!("{:?}",v[0]);
}
// Output
// 20
// Values in a vector can also be fetched using reference to the collection.

fn main() {
    let mut v = Vec::new();
    v.push(20);
    v.push(30);
    v.push(40);
    v.push(500);

    for i in &v {
        println!("{}",i);
    }
    println!("{:?}",v);
}
// Output
// 20
// 30
// 40
// 500
// [20, 30, 40, 500]