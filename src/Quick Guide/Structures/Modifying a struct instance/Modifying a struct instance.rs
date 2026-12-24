// Modifying a struct instance
// To modify an instance, the instance variable should be marked mutable. The below example declares and initializes a structure named Employee and later modifies value of the age field to 40 from 50.
//
// main.rs
struct Employee {
    name:String,
    company:String,
    age:u32
}
fn main() {
    let mut emp1 = Employee {
        company:String::from("TutorialsPoint"),
        name:String::from("Mohtashim"),
        age:50
    };
    emp1.age = 40;
    println!("Name is :{} company is {} age is {}",emp1.name,emp1.company,emp1.age);
}
// Output
// Name is :Mohtashim company is TutorialsPoint age is 40