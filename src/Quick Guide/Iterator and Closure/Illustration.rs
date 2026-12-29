// Illustration
// The following example defines a closure is_even within the function main(). The closure returns true if a number is even and returns false if the number is odd.

fn main(){
    let is_even = |x| {
        x%2==0
    };
    let no = 13;
    println!("{} is even ? {}",no,is_even(no));
}
// Output
// 13 is even ? false