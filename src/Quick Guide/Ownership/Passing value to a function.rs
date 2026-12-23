// Passing value to a function
// The ownership of a value also changes when we pass an object in the heap to a closure or function.

fn main(){
    let v = vec![1,2,3];     // vector v owns the object in heap
    let v2 = v;              // moves ownership to v2
    display(v2);             // v2 is moved to display and v2 is invalidated
    println!("In main {:?}",v2);    //v2 is No longer usable here
}
fn display(v:Vec<i32>){
    println!("inside display {:?}",v);
}
// Output
// error[E0382]: borrow of moved value: `v2`
// --> main.rs:5:28
// |
// 3 |    let v2 = v;              // moves ownership to v2
// |        -- move occurs because `v2` has type `std::vec::Vec<i32>`, which does not implement the `Copy` trait
// 4 |    display(v2);             // v2 is moved to display and v2 is invalidated
// |            -- value moved here
// 5 |    println!("In main {:?}",v2);    //v2 is No longer usable here
// |                            ^^ value borrowed here after move