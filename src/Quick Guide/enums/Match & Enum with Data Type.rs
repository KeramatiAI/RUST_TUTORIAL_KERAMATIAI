// Match & Enum with Data Type
// It is possible to add data type to each variant of an enum. In the following example, Name and Usr_ID variants of the enum are of String and integer types respectively. The following example shows the use of match statement with an enum having a data type.
//
// main.rs
// The `derive` attribute automatically creates the implementation
// required to make this `enum` printable with `fmt::Debug`.
#[derive(Debug)]
enum GenderCategory {
    Name(String),Usr_ID(i32)
}
fn main() {
    let p1 = GenderCategory::Name(String::from("Mohtashim"));
    let p2 = GenderCategory::Usr_ID(100);
    println!("{:?}",p1);
    println!("{:?}",p2);

    match p1 {
        GenderCategory::Name(val)=> {
            println!("{}",val);
        }
        GenderCategory::Usr_ID(val)=> {
            println!("{}",val);
        }
    }
}
//
