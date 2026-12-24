// Match Statement and Enum
// The match statement can be used to compare values stored in an enum. The following example defines a function, print_size, which takes CarType enum as parameter. The function compares the parameter values with a pre-defined set of constants and displays the appropriate message.
//
// main.rs
enum CarType {
    Hatch,
    Sedan,
    SUV
}
fn print_size(car:CarType) {
    match car {
        CarType::Hatch => {
            println!("Small sized car");
        },
        CarType::Sedan => {
            println!("medium sized car");
        },
        CarType::SUV =>{
            println!("Large sized Sports Utility car");
        }
    }
}
fn main(){
    print_size(CarType::SUV);
    print_size(CarType::Hatch);
    print_size(CarType::Sedan);
}
// Output
// Large sized Sports Utility car
// Small sized car
// medium sized car