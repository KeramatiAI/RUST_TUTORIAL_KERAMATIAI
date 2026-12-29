// Illustration - into_iter()
// This function uses the concept of ownership. It moves values in the collection into an iter object, i.e., the collection is consumed and it is no longer available for reuse.

fn main(){
    let names = vec!["Kannan", "Mohtashim", "Kiran"];
    for name in names.into_iter() {
        match name {
            "Mohtashim" => println!("There is a rustacean among us!"),
            _ => println!("Hello {}", name),
        }
    }
    // cannot reuse the collection after iteration
    //println!("{:?}",names);
    //Error:Cannot access after ownership move
}
// Output
// Hello Kannan
// There is a rustacean among us!
// Hello Kiran