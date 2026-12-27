// Illustration - insert()
// Adds a value to the set. A HashSet does not add duplicate values to the collection.

use std::collections::HashSet;
fn main() {
    let mut names = HashSet::new();

    names.insert("Mohtashim");
    names.insert("Kannan");
    names.insert("TutorialsPoint");
    names.insert("Mohtashim");//duplicates not added

    println!("{:?}",names);
}
// Output
// {"TutorialsPoint", "Kannan", "Mohtashim"}