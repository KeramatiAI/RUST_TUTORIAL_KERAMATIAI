// Use Keyword
// The use keyword helps to import a public module.
//
// Syntax
use public_module_name::function_name;
// Illustration
pub mod movies {
    pub fn play(name:String) {
        println!("Playing movie {}",name);
    }
}
use movies::play;
fn main(){
    play("Herold and Kumar ".to_string());
}
// Output
// Playing movie Herold and Kumar