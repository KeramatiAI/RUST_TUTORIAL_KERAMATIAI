// Illustration: Pass by reference
fn main() {
    let mut arr = [10,20,30];
    update(&mut arr);
    print!("Inside main {:?}",arr);
}
fn update(arr:&mut [i32;3]){
    for i in 0..3 {
        arr[i] = 0;
    }
    println!("Inside update {:?}",arr);
}
// Output
// Inside update [0, 0, 0]
// Inside main [0, 0, 0]