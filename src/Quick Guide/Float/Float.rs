// Float
// Float data type in Rust can be classified as f32 and f64. The f32 type is a single-precision float, and f64 has double precision. The default type is f64. Consider the following example to understand more about the float data type.
//
// main.rs
fn main() {
    let result = 10.00;        //f64 by default
    let interest:f32 = 8.35;
    let cost:f64 = 15000.600;  //double precision

    println!("result value is {}",result);
    println!("interest is {}",interest);
    println!("cost is {}",cost);
}
// Output
// The output will be as shown below −
//
// interest is 8.35
// cost is 15000.6