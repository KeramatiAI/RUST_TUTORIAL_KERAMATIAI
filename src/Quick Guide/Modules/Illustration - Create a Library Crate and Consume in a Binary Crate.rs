// // Illustration - Create a Library Crate and Consume in a Binary Crate
// // Let us create a library crate named movie_lib, which contains a module movies. To build the movie_lib library crate, we will use the tool cargo.
// //
// // Step 1 - Create Project folder
// // Create a folder movie-app followed by a sub-folder movie-lib. After the folder and sub-folder are created, create an src folder and a Cargo.toml file in this directory. The source code should go in the src folder. Create the files lib.rs and movies.rs in the src folder. The Cargo.toml file will contain the metadata of the project like version number, author name, etc.
// //
// // The project directory structure will be as shown below −
//
// movie-app
// movie-lib/
// -->Cargo.toml
// -->src/
// lib.rs
// movies.rs
// Step 2 - Edit the Cargo.toml file to add project metadata
// [package]
// name = "movies_lib"
// version = "0.1.0"
// authors = ["Mohtashim"]
// Step 3 - Edit the lib.rs file.
// Add the following module definition to this file.
//
// pub mod movies;
// The above line creates a public module − movies.
//
// Step 4 - Edit the movies.rs file
// This file will define all functions for the movies module.
//
// pub fn play(name:String){
//     println!("Playing movie {} :movies-app",name);
// }
// The above code defines a function play() that accepts a parameter and prints it to the console.
//
// Step 5 - Build the library crate
// Build app using the cargo build command to verify if the library crate is structured properly. Make sure you are at root of project − the movie-app folder. The following message will be displayed in the terminal if the build succeeds.
//
// D:\Rust\movie-lib> cargo build
// Compiling movies_lib v0.1.0 (file:///D:/Rust/movie-lib)
// Finished dev [unoptimized + debuginfo] target(s) in 0.67s
// Step 6 - Create a test application
// Create another folder movie-lib-test in the movie-app folder followed by a Cargo.toml file and the src folder. This project should have main method as this is a binary crate, which will consume the library crate created previously. Create a main.rs file in the src folder. The folder structure will be as shown.
//
// movie-app
// movie-lib
// // already completed
//
// movie-lib-test/
// -->Cargo.toml
// -->src/
// main.rs
// Step 7 - Add the following in the Cargo.toml file
// [package]
// name = "test_for_movie_lib"
// version = "0.1.0"
// authors = ["Mohtashim"]
//
// [dependencies]
// movies_lib = { path = "../movie-lib" }
// NOTE − The path to the library folder is set as dependencies. The following diagram shows the contents of both the projects.
//
// Cargo Toml File
// Step 8 - Add the following to main.rs file
// extern crate movies_lib;
// use movies_lib::movies::play;
// fn main() {
//     println!("inside main of test ");
//     play("Tutorialspoint".to_string())
// }
// The above code imports an external package called movies_lib. Check the Cargo.toml of current project to verify the crate name.
//
// Step 9 - Use of cargo build and cargo run
// We will use the cargo build and cargo run to build the binary project and execute it as shown below −
//
// cargo run
// Rust - Collections
// Rust's standard collection library provides efficient implementations of the most common general-purpose programming data structures. This chapter discusses the implementation of the commonly used collections − Vector, HashMap and HashSet.