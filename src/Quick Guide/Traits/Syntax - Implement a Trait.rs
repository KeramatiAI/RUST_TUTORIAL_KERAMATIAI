// Syntax - Implement a Trait
// impl some_trait for structure_name {
//     // implement method1() there..
//     fn method1(&self ){
//     }
// }
// The following examples defines a trait Printable with a method print(), which is implemented by the structure book.
//
// main.rs
fn main(){
    //create an instance of the structure
    let b1 = Book {
        id:1001,
        name:"Rust in Action"
    };
    b1.print();
}
//declare a structure
struct Book {
    name:&'static str,
    id:u32
}
//declare a trait
trait Printable {
    fn print(&self);
}
//implement the trait
impl Printable for Book {
    fn print(&self){
        println!("Printing book with id:{} and name {}",self.id,self.name)
    }
}
// Output
// Printing book with id:1001 and name Rust in Action