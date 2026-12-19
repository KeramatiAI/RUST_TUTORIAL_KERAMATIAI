// Integer Overflow
// An integer overflow occurs when the value assigned to an integer variable exceeds the Rust defined range for the data type. Let us understand this with an example −

fn main() {
    let age:u8 = 255;

    // 0 to 255 only allowed for u8
    let weight:u8 = 256;   //overflow value is 0
    let height:u8 = 257;   //overflow value is 1
    let score:u8 = 258;    //overflow value is 2

    println!("age is {} ",age);
    println!("weight is {}",weight);
    println!("height is {}",height);
    println!("score is {}",score);
}
// Output
// The valid range of unsigned u8 variable is 0 to 255. In the above example, the variables are assigned values greater than 255 (upper limit for an integer variable in Rust). On execution, the above code will return a errors − error − literal out of range for u8 for weight, height and score variables. The final output with errors is as shown below −
//
// Compilation Error:
// error: literal out of range for `u8`
// --> main.rs:5:20
// |
// 5 |    let weight:u8 = 256;   //overflow value is 0
// |                    ^^^
// |
// = note: `#[deny(overflowing_literals)]` on by default
//
// error: literal out of range for `u8`
// --> main.rs:6:20
// |
// 6 |    let height:u8 = 257;   //overflow value is 1
// |                    ^^^
//
// error: literal out of range for `u8`
// --> main.rs:7:19
// |
// 7 |    let score:u8 = 258;    //overflow value is 2
// |                   ^^^
//
// error: aborting due to 3 previous errors