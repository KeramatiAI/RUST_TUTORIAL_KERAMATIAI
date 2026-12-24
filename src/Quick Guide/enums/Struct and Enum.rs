// Struct and Enum
// The following example defines a structure Person. The field gender is of the type GenderCategory (which is an enum) and can be assigned either Male or Female as value.
//
// main.rs
// // The `derive` attribute automatically creates the implementation
// // required to make this `enum` printable with `fmt::Debug`.

#[derive(Debug)]
enum GenderCategory {
    Male,Female
}

// The `derive` attribute automatically creates the implementation
// required to make this `struct` printable with `fmt::Debug`.
#[derive(Debug)]
struct Person {
    name:String,
    gender:GenderCategory
}

fn main() {
    let p1 = Person {
        name:String::from("Mohtashim"),
        gender:GenderCategory::Male
    };
    let p2 = Person {
        name:String::from("Amy"),
        gender:GenderCategory::Female
    };
    println!("{:?}",p1);
    println!("{:?}",p2);
}
// The example creates objects p1 and p2 of type Person and initializes the attributes, name and gender for each of these objects.
//
// Output
// Person { name: "Mohtashim", gender: Male }
// Person { name: "Amy", gender: Female }