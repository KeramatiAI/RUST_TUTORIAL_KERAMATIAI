// Delete a file
// The following example uses the remove_file() function to delete a file. The expect() function returns a custom message in case an error occurs.

use std::fs;
fn main() {
    fs::remove_file("data.txt").expect("could not remove file");
    println!("file is removed");
}
// Output
// file is removed