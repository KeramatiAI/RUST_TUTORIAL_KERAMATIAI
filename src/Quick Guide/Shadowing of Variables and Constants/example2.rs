// Unlike variables, constants cannot be shadowed. If variables in the above program are replaced with constants, the compiler will throw an error.
//
// main.rs
fn main() {
    const NAME:&str = "Mohtashim";
    const NAME:usize = NAME.len();
    //Error : `NAME` already defined
    println!("name changed to integer : {}",NAME);
}
// Output
// Result of execution of above code is as follow −
//
// error: expected one of `!`, `(`, `::`, `<`, or `=`, found `;`
// --> main.rs:2:19
// |
// 2 |    const NAME:&str = "Mohtashim";
// |                   ^ expected one of `!`, `(`, `::`, `<`, or `=` here
//
// error: aborting due to previous error