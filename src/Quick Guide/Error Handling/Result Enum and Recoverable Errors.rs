// Result Enum and Recoverable Errors
// Enum Result <T,E> can be used to handle recoverable errors. It has two variants − OK and Err. T and E are generic type parameters. T represents the type of the value that will be returned in a success case within the OK variant, and E represents the type of the error that will be returned in a failure case within the Err variant.
//
// enum Result<T,E> {
//     OK(T),
//     Err(E)
// }
// Let us understand this with the help of an example −
//
// use std::fs::File;
// fn main() {
//     let f = File::open("main.jpg");
//     //this file does not exist
//     println!("{:?}",f);
// }
// Output
// The program returns OK(File) if the file already exists and Err(Error) if the file is not found.
//
// Err(Error { repr: Os { code: 2, message: "No such file or directory" } })
// Let us now see how to handle the Err variant.
//
// The following example handles an error returned while opening file using the match statement
//
// use std::fs::File;
// fn main() {
//     let f = File::open("main.jpg");   // main.jpg doesn't exist
//     match f {
//         Ok(f)=> {
//             println!("file found {:?}",f);
//         },
//         Err(e)=> {
//             println!("file not found \n{:?}",e);   //handled error
//         }
//     }
//     println!("end of main");
// }
// NOTE − The program prints end of the main event though file was not found. This means the program has handled error gracefully.
//
// Output
// file not found
// Os { code: 2, kind: NotFound, message: "The system cannot find the file specified." }
// end of main