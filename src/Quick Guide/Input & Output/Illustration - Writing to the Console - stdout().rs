// Illustration - Writing to the Console - stdout()
// The print! or println! macros can be used to display text on the console. However, you can also use the write() standard library function to display some text to the standard output.
//
// Let us consider an example to understand this.

use std::io::Write;
fn main() {
    let b1 = std::io::stdout().write("Tutorials ".as_bytes()).unwrap();
    let b2 = std::io::stdout().write(String::from("Point").as_bytes()).unwrap();
    std::io::stdout().write(format!("\nbytes written {}",(b1+b2)).as_bytes()).unwrap();
}
// Output
// Tutorials Point
// bytes written 15
// The stdout() standard library function returns a handle to the standard output stream of the current process, to which the write function can be applied. The write() method returns an enum, Result. The unwrap() is a helper method to extract the actual result from the enumeration. The unwrap method will send panic if an error occurs.
//
// NOTE − File IO is discussed in the next chapter.