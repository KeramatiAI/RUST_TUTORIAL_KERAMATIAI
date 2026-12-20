// Illustration: replace()
// The replace() function takes two parameters − the first parameter is a string pattern to search for and the second parameter is the new value to be replaced. In the above example, Hello appears two times in the name1 string.
//
// The replace function replaces all occurrences of the string Hello with Howdy.
//
// main.rs
fn main(){
    let name1 = "Hello Davoud Keramati ,
   Hello!".to_string();         //String object
    let name2 = name1.replace("Hello","Howdy");    //find and replace
    println!("{}",name2);
}
// Output
// The above program generates the following output −
//
// Howdy Davoud Keramati ,
// Howdy!