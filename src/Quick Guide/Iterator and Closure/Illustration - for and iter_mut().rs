// Illustration - for and iter_mut()
// This function is like the iter() function. However, this function can modify elements within the collection.

fn main() {
    let mut names = vec!["Kannan", "Mohtashim", "Kiran"];
    for name in names.iter_mut() {
        match name {
            &mut "Mohtashim" => println!("There is a rustacean among us!"),
            _ => println!("Hello {}", name),
        }
    }
    println!("{:?}",names);
    //// reusing the collection after iteration
}
// Output
// Hello Kannan
// There is a rustacean among us!
// Hello Kiran
// ["Kannan", "Mohtashim", "Kiran"]