// Illustration: Creating a Vector - new()
// To create a vector, we use the static method new−

fn main() {
    let mut v = Vec::new();
    v.push(20);
    v.push(30);
    v.push(40);

    println!("size of vector is :{}",v.len());
    println!("{:?}",v);
}
// The above example creates a Vector using the static method new() that is defined in structure Vec. The push(val) function appends the value passed as parameter to the collection. The len() function returns the length of the vector.
//
// Output
// size of vector is :3
// [20, 30, 40]