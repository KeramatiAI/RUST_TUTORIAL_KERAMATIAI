// Illustration
// The is_even function returns an error if the number is not an even number. The main() function handles this error.

fn main(){
    let result = is_even(13);
    match result {
        Ok(d)=>{
            println!("no is even {}",d);
        },
        Err(msg)=>{
            println!("Error msg is {}",msg);
        }
    }
    println!("end of main");
}
fn is_even(no:i32)->Result<bool,String> {
    if no%2==0 {
        return Ok(true);
    } else {
        return Err("NOT_AN_EVEN".to_string());
    }
}
// NOTE − Since the main function handles error gracefully, the end of main statement is printed.
//
// Output
// Error msg is NOT_AN_EVEN
// end of main