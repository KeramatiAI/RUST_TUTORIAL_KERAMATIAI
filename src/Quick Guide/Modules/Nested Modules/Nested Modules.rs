// Nested Modules
// Modules can also be nested. The comedy module is nested within the english module, which is further nested in the movies module. The example given below defines a function play inside the movies/english/comedy module.
//
// main.rs
pub mod movies {
    pub mod english {
        pub mod comedy {
            pub fn play(name:String) {
                println!("Playing comedy movie {}",name);
            }
        }
    }
}
use movies::english::comedy::play;
// importing a public module

fn main() {
    // short path syntax
    play("Herold and Kumar".to_string());
    play("The Hangover".to_string());

    //full path syntax
    movies::english::comedy::play("Airplane!".to_string());
}
// Output
// Playing comedy movie Herold and Kumar
// Playing comedy movie The Hangover
// Playing comedy movie Airplane!