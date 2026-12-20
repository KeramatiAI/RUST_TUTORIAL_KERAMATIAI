// Illustration: split() string
// The split() string method returns an iterator over substrings of a string slice, separated by characters matched by a pattern. The limitation of the split() method is that the result cannot be stored for later use. The collect method can be used to store the result returned by split() as a vector.
//
// main.rs
fn main() {
    let fullname = "Kannan,Sudhakaran,Tutorialspoint";

    for token in fullname.split(","){
        println!("token is {}",token);
    }

    //store in a Vector
    println!("\n");
    let tokens:Vec<&str>= fullname.split(",").collect();
    println!("firstName is {}",tokens[0]);
    println!("lastname is {}",tokens[1]);
    println!("company is {}",tokens[2]);
}
// The above example splits the string fullname, whenever it encounters a comma (,).
//
// Output
// token is Kannan
// token is Sudhakaran
// token is Tutorialspoint
//
// firstName is Kannan
// lastname is Sudhakaran
// company is Tutorialspoint