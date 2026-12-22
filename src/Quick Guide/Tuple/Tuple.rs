// Tuple
// Tuple is a compound data type. A scalar type can store only one type of data. For example, an i32 variable can store only a single integer value. In compound types, we can store more than one value at a time and it can be of different types.
//
// Tuples have a fixed length - once declared they cannot grow or shrink in size. The tuple index starts from 0.
//
// Syntax
// //Syntax1
// let tuple_name:(data_type1,data_type2,data_type3) = (value1,value2,value3);
//
// //Syntax2
// let tuple_name = (value1,value2,value3);
// Example
// The following example displays the values in a tuple.

fn main() {
    let tuple:(i32,f64,u8) = (-325,4.9,22);
    println!("{:?}",tuple);
}
// The println!("{ }",tuple) syntax cannot be used to display values in a tuple. This is because a tuple is a compound type. Use the println!("{:?}", tuple_name) syntax to print values in a tuple.
//
// Output
// (-325, 4.9, 22)