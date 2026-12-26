// Illustration - get()
// Returns a reference to the value corresponding to the key. The following example retrieves the value for key KL in the HashMap.

use std::collections::HashMap;
fn main() {
    let mut stateCodes = HashMap::new();
    stateCodes.insert("KL","Kerala");
    stateCodes.insert("MH","Maharashtra");
    println!("size of map is {}",stateCodes.len());
    println!("{:?}",stateCodes);

    match stateCodes.get(&"KL") {
        Some(value)=> {
            println!("Value for key KL is {}",value);
        }
        None => {
            println!("nothing found");
        }
    }
}
// Output
// size of map is 2
// {"KL": "Kerala", "MH": "Maharashtra"}
// Value for key KL is Kerala