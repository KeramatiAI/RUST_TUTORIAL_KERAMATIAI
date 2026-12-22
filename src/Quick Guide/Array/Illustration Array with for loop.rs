// Illustration: Array with for loop
// The following example iterates through an array and prints the indexes and their corresponding values. The loop retrieves values from index 0 to 4 (index of the last array element).

fn main(){
    let arr:[i32;4] = [10,20,30,40];
    println!("array is {:?}",arr);
    println!("array size is :{}",arr.len());

    for index in 0..4 {
        println!("index is: {} & value is : {}",index,arr[index]);
    }
}
// Output
// array is [10, 20, 30, 40]
// array size is :4
// index is: 0 & value is : 10
// index is: 1 & value is : 20
// index is: 2 & value is : 30
// index is: 3 & value is : 40