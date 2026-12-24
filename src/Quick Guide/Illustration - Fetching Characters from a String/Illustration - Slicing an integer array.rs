// Illustration - Slicing an integer array
// The main() function declares an array with 5 elements. It invokes the use_slice() function and passes to it a slice of three elements (points to the data array). The slices are passed by reference. The use_slice() function prints the value of the slice and its length.
//
// main.rs
fn main(){
    let data = [10,20,30,40,50];
    use_slice(&data[1..4]);
    //this is effectively borrowing elements for a while
}
fn use_slice(slice:&[i32]) {
    // is taking a slice or borrowing a part of an array of i32s
    println!("length of slice is {:?}",slice.len());
    println!("{:?}",slice);
}
// Output
// length of slice is 3
// [20, 30, 40]