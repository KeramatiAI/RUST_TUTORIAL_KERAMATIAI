// Illustration
fn main() {
    let result = 10;    // i32 by default
    let age:u32 = 20;
    let sum:i32 = 5-15;
    let mark:isize = 10;
    let count:usize = 30;
    println!("result value is {}",result);
    println!("sum is {} and age is {}",sum,age);
    println!("mark is {} and count is {}",mark,count);
}
// Output
// The output will be as given below −
//
// result value is 10
// sum is -10 and age is 20
// mark is 10 and count is 30
// The above code will return a compilation error if you replace the value of age with a floating-point value.