// Illustration: contains_key()
// Returns true if the map contains a value for the specified key.

use std::collections::HashMap;
fn main() {
    let mut stateCodes = HashMap::new();
    stateCodes.insert("KL","Kerala");
    stateCodes.insert("MH","Maharashtra");
    stateCodes.insert("GJ","Gujarat");

    if stateCodes.contains_key(&"GJ") {
        println!("found key");
    }
}
// Output
// found key