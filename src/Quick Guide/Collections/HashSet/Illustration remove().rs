// Illustration: remove()
// Removes a value from the set.

use std::collections::HashSet;

fn main() {
    let mut names = HashSet::new();
    names.insert("Mohtashim");
    names.insert("Kannan");
    names.insert("TutorialsPoint");
    println!("length of the Hashset: {}",names.len());
    names.remove(&"Kannan");
    println!("length of the Hashset after remove() : {}",names.len());
}
// Output
// length of the Hashset: 3
// length of the Hashset after remove() : 2