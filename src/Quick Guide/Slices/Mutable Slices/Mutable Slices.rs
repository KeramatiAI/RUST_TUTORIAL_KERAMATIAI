// Mutable Slices
// The &mut keyword can be used to mark a slice as mutable.
//
// main.rs
fn main(){
    let mut data = [10,20,30,40,50];
    use_slice(&mut data[1..4]);
    // passes references of 20, 30 and 40
    println!("{:?}",data);
}
fn use_slice(slice:&mut [i32]) {
    println!("length of slice is {:?}",slice.len());
    println!("{:?}",slice);
    slice[0] = 1010; // replaces 20 with 1010
}
// Output
// length of slice is 3
// [20, 30, 40]
// [10, 1010, 30, 40, 50]
// The above code passes a mutable slice to the use_slice() function. The function modifies the second element of the original array.