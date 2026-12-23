// Transferring Ownership
// The ownership of value can be transferred by −
//
// Assigning value of one variable to another variable.
//
// Passing value to a function.
//
// Returning value from a function.
//
// Assigning value of one variable to another variable
// The key selling point of Rust as a language is its memory safety. Memory safety is achieved by tight control on who can use what and when restrictions.
//
// Consider the following snippet −

fn main(){
    let v = vec![1,2,3];
    // vector v owns the object in heap

    //only a single variable owns the heap memory at any given time
    let v2 = v;
    // here two variables owns heap value,
    //two pointers to the same content is not allowed in rust

    //Rust is very smart in terms of memory access ,so it detects a race condition
    //as two variables point to same heap

    println!("{:?}",v);
}
// Output
// warning: unused variable: `v2`
// --> main.rs:6:8
// |
// 6 |    let v2 = v;
// |        ^^ help: consider prefixing with an underscore: `_v2`
// |
// = note: `#[warn(unused_variables)]` on by default
//
// error[E0382]: borrow of moved value: `v`
// --> main.rs:13:20
// |
// 2  |    let v = vec![1,2,3];
// |        - move occurs because `v` has type `std::vec::Vec`, which does not implement the `Copy` trait
// ...
// 6  |    let v2 = v;
// |             - value moved here
// ...
// 13 |    println!("{:?}",v);
// |                    ^ value borrowed here after move
//
// error: aborting due to previous error
// The above example declares a vector v. The idea of ownership is that only one variable binds to a resource, either v binds to resource or v2 binds to the resource. The above example throws an error − use of moved value: `v`. This is because the ownership of the resource is transferred to v2. It means the ownership is moved from v to v2 (v2=v) and v is invalidated after the move.