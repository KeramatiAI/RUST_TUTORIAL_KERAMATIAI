// Passing Arrays as Parameters to Functions
// An array can be passed by value or by reference to functions.
//
// Illustration: Pass by value
fn main() {
    let arr = [10,20,30];
    update(arr);

    print!("Inside main {:?}",arr);
}
fn update(mut arr:[i32;3]){
    for i in 0..3 {
        arr[i] = 0;
    }
    println!("Inside update {:?}",arr);
}
// Output
// Inside update [0, 0, 0]
// Inside main [10, 20, 30]
