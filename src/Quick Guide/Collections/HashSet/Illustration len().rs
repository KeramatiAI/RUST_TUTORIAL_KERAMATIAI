// Illustration: len()
// Returns the number of elements in the set.

use std::collections::HashSet;
fn main() {
    let mut names = HashSet::new();
    names.insert("Mohtashim");
    names.insert("Kannan");
    names.insert("TutorialsPoint");
    println!("size of the set is {}",names.len());
}
// Output
// size of the set is 3
// Illustration - iter()