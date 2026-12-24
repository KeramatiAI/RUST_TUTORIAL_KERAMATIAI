// Illustration: Defining a Module
// The example defines a public module − movies. The module contains a function play() that accepts a parameter and prints its value.
//
// main.rs
pub mod movies {
    pub fn play(name:String) {
        println!("Playing movie {}",name);
    }
}
fn main(){
    movies::play("Herold and Kumar".to_string());
}
// Output
// Playing movie Herold and Kumar