// unwrap()
// The unwrap() function returns the actual result an operation succeeds. It returns a panic with a default error message if an operation fails. This function is a shorthand for match statement. This is shown in the example below −
//
// main.rs
fn main(){
    let result = is_even(10).unwrap();
    println!("result is {}",result);
    println!("end of main");
}
fn is_even(no:i32)->Result<bool,String> {
    if no%2==0 {
        return Ok(true);
    } else {
        return Err("NOT_AN_EVEN".to_string());
    }
}
// Output
// result is true
// end of main
// Modify the above code to pass an odd number to the is_even() function.
//
// The unwrap() function will panic and return a default error message as shown below
//
// thread 'main' panicked at 'called `Result::unwrap()` on
// an `Err` value: "NOT_AN_EVEN"', libcore\result.rs:945:5
// note: Run with `RUST_BACKTRACE=1` for a backtrace