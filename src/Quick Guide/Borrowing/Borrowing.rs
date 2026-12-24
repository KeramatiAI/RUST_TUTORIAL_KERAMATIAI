// Borrowing
// It is very inconvenient to pass the ownership of a variable to another function and then return the ownership. Rust supports a concept, borrowing, where the ownership of a value is transferred temporarily to an entity and then returned to the original owner entity.
//
// Example - Borrowing
// Consider the following −
//
// main.rs
fn main(){
    // a list of nos
    let v = vec![10,20,30];
    print_vector(v);
    println!("{}",v[0]); // this line gives error
}
fn print_vector(x:Vec<i32>){
    println!("Inside print_vector function {:?}",x);
}
// Output
// The main function invokes a function print_vector(). A vector is passed as parameter to this function. The ownership of the vector is also passed to the print_vector() function from the main(). The above code will result in an error as shown below when the main() function tries to access the vector v.
//
// error[E0382]: borrow of moved value: `v`
// --> main.rs:5:18
// |
// 3 |    let v = vec![10,20,30];
// |        - move occurs because `v` has type `std::vec::Vec<i32>`, which does not implement the `Copy` trait
// 4 |    print_vector(v);
// |                 - value moved here
// 5 |    println!("{}",v[0]); // this line gives error
// |                  ^ value borrowed here after move
// This is because a variable or value can no longer be used by the function that originally owned it once the ownership is transferred to another function.