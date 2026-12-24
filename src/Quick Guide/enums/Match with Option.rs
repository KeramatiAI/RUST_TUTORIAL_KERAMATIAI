// Match with Option
// The example of is_even function, which returns Option type, can also be implemented with match statement as shown below −
//
// main.rs
fn main() {
    match is_even(5) {
        Some(data) => {
            if data==true {
                println!("Even no");
            }
        },
        None => {
            println!("not even");
        }
    }
}
fn is_even(no:i32)->Option<bool> {
    if no%2 == 0 {
        Some(true)
    } else {
        None
    }
}
// Output
// not even