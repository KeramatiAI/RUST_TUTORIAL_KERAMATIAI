// Illustration: Using the iter() function
// The iter() function fetches values of all elements in an array.

fn main(){

    let arr:[i32;4] = [10,20,30,40];
    println!("array is {:?}",arr);
    println!("array size is :{}",arr.len());

    for val in arr.iter(){
        println!("value is :{}",val);
    }
}
// Output
// array is [10, 20, 30, 40]
// array size is :4
// value is :10
// value is :20
// value is :30
// value is :40