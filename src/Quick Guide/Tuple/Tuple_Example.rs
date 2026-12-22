// Example
// The following example prints individual values in a tuple.

fn main() {
    let tuple:(i32,f64,u8) = (-325,4.9,22);
    println!("integer is :{:?}",tuple.0);
    println!("float is :{:?}",tuple.1);
    println!("unsigned integer is :{:?}",tuple.2);
}
// Output
// integer is :-325
// float is :4.9
// unsigned integer is :2