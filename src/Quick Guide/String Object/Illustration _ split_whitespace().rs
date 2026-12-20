// Illustration:split_whitespace()
// The split_whitespace() splits the input string into different strings. It returns an iterator so we are iterating through the tokens as shown below −
//
// main.rs
fn main(){
    let msg = "Tutorials Point has good t
   utorials".to_string();
    let mut i = 1;

    for token in msg.split_whitespace(){
        println!("token {} {}",i,token);
        i+=1;
    }
}
// Output
// token 1 Tutorials
// token 2 Point
// token 3 has
// token 4 good
// token 5 tutorials