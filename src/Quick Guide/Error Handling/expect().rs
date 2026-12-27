// expect()
// The program can return a custom error message in case of a panic. This is shown in the following example −
//
// main.rs
use std::fs::File;
fn main(){
    let f = File::open("pqr.txt").expect("File not able to open");
    //file does not exist
    println!("end of main");
}
// The function expect() is similar to unwrap(). The only difference is that a custom error message can be displayed using expect.
//
// Output
// thread 'main' panicked at 'File not able to open: Error { repr: Os
// { code: 2, message: "No such file or directory" } }', src/libcore/result.rs:860
// note: Run with `RUST_BACKTRACE=1` for a backtrace.