// Illustration: Generic Structure
// The type parameter represents a type, which the compiler will fill in later.

struct Data<T> {
    value:T,
}
fn main() {
    //generic type of i32
    let t:Data<i32> = Data{value:350};
    println!("value is :{} ",t.value);
    //generic type of String
    let t2:Data<String> = Data{value:"Tom".to_string()};
    println!("value is :{} ",t2.value);
}
// The above example declares a generic structure named Data. The <T> type indicates some data type. The main() function creates two instances − an integer instance and a string instance, of the structure.
//
// Output
// value is :350
// value is :Tom