// Destructing
// Destructing assignment is a feature of rust wherein we unpack the values of a tuple. This is achieved by assigning a tuple to distinct variables.
//
// Example
// Consider the following example −

fn main(){
    let b:(i32,bool,f64) = (30,true,7.9);
    print(b);
}
fn print(x:(i32,bool,f64)){
    println!("Inside print method");
    let (age,is_male,cgpa) = x; //assigns a tuple to distinct variables
    println!("Age is {} , isMale? {},cgpa is {}",age,is_male,cgpa);
}
// Variable x is a tuple which is assigned to the let statement. Each variable - age, is_male and cgpa will contain the corresponding values in a tuple.
//
// Output
// Inside print method
// Age is 30 , isMale? true,cgpa is 7.9