// Example
// The following example passes a tuple as parameter to a function. Tuples are passed by value to functions.

fn main(){
    let b:(i32,bool,f64) = (110,true,10.9);
    print(b);
}
//pass the tuple as a parameter

fn print(x:(i32,bool,f64)){
    println!("Inside print method");
    println!("{:?}",x);
}
// Output
// Inside print method
// (110, true, 10.9)