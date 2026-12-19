// Character
// The character data type in Rust supports numbers, alphabets, Unicode and special characters. Use the char keyword to declare a variable of character data type. Rusts char type represents a Unicode Scalar Value, which means it can represent a lot more than just ASCII. Unicode Scalar Values range from U+0000 to U+D7FF and U+E000 to U+10FFFF inclusive.
//
// Let us consider an example to understand more about the Character data type.

fn main() {
    let special_character = '@'; //default
    let alphabet:char = 'A';

    println!("special character is {}",special_character);
    println!("alphabet is {}",alphabet);
}
// Output
// The output of the above code will be −
//
// special character is @
// alphabet is A