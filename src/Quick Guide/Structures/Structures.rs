// Structures
// Arrays are used to represent a homogeneous collection of values. Similarly, a structure is another user defined data type available in Rust that allows us to combine data items of different types, including another structure. A structure defines data as a key-value pair.
//
// Syntax - Declaring a structure
// The struct keyword is used to declare a structure. Since structures are statically typed, every field in the structure must be associated with a data type. The naming rules and conventions for a structure is like that of a variable. The structure block must end with a semicolon.
//
// struct Name_of_structure {
//     field1:data_type,
//     field2:data_type,
//     field3:data_type
// }
// Syntax - Initializing a structure
// After declaring a struct, each field should be assigned a value. This is known as initialization.
//
// let instance_name = Name_of_structure {
// field1:value1,
// field2:value2,
// field3:value3
// };
// NOTE the semicolon, Syntax: Accessing values in a structure. Use the dot notation to access value of a specific field as instance_name.field1.
//
// main.rs
struct Employee {
    name:String,
    company:String,
    age:u32
}
fn main() {
    let emp1 = Employee {
        company:String::from("TutorialsPoint"),
        name:String::from("Mohtashim"),
        age:50
    };
    println!("Name is :{} company is {} age is {}",emp1.name,emp1.company,emp1.age);
}
// The above example declares a struct Employee with three fields name, company and age of types. The main() initializes the structure. It uses the println! macro to print values of the fields defined in the structure.
//
// Output
// Name is :Mohtashim company is TutorialsPoint age is 50