// Illustration
fn main(){
    let val = 10;
    // declared outside
    let closure2 = |x| {
        x + val //inner function accessing outer fn variable
    };
    println!("{}",closure2(2));
}
// The main() function declares a variable val and a closure. The closure accesses the variable declared in the outer function main().
//
// Output
// 12