// Illustration: insert()
// Inserts a key/value pair into the HashMap.

use std::collections::HashMap;
fn main(){
    let mut stateCodes = HashMap::new();
    stateCodes.insert("KL","Kerala");
    stateCodes.insert("MH","Maharashtra");
    println!("{:?}",stateCodes);
}
// The above program creates a HashMap and initializes it with 2 key-value pairs.
//
// Output
// {"KL": "Kerala", "MH": "Maharashtra"}