// Rust - Hello World Example
// This chapter explains the basic syntax of Rust language through a HelloWorld example.
//
// Create a HelloWorld-App folder and navigate to that folder on terminal
//
// C:\Users\Admin>mkdir HelloWorld-App
// C:\Users\Admin>cd HelloWorld-App
// C:\Users\Admin\HelloWorld-App>
// To create a Rust file, execute the following command −
//
// C:\Users\Admin\HelloWorld-App>notepad Hello.rs
// Rust program files have an extension .rs. The above command creates an empty file Hello.rs and opens it in NOTEpad. Add the code given below to this file −

fn main(){
    println!("Rust says Hello to TutorialsPoint !!");
}
// The above program defines a function main fn main(). The fn keyword is used to define a function. The main() is a predefined function that acts as an entry point to the program. println! is a predefined macro in Rust. It is used to print a string (here Hello) to the console. Macro calls are always marked with an exclamation mark !.
//
// Compile the Hello.rs file using rustc.
//
// C:\Users\Admin\HelloWorld-App>rustc Hello.rs
// Upon successful compilation of the program, an executable file (file_name.exe) is generated. To verify if the .exe file is generated, execute the following command.
//
// C:\Users\Admin\HelloWorld-App>dir
// //lists the files in folder
// Hello.exe
// Hello.pdb
// Hello.rs
// Execute the Hello.exe file and verify the output.