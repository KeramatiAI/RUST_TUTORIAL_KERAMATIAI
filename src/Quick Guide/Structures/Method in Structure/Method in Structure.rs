// Static Method in Structure
// Static methods can be used as utility methods. These methods exist even before the structure is instantiated. Static methods are invoked using the structure's name and can be accessed without an instance. Unlike normal methods, a static method will not take the &self parameter.
//
// Syntax - Declaring a static method
// A static method like functions and other methods can optionally contain parameters.

impl Structure_Name {
    //static method that creates objects of the Point structure
    fn method_name(param1: datatype, param2: datatype) -> return_type {
        // logic goes here
    }
}
// Syntax - Invoking a static method
// The structure_name :: syntax is used to access a static method.

// structure_name::method_name(v1,v2)
// Illustration
// The following example uses the getInstance method as a factory class that creates and returns instances of the structure Point.

//declare a structure
struct Point {
    x: i32,
    y: i32,
}
impl Point {
    //static method that creates objects of the Point structure
    fn getInstance(x: i32, y: i32) -> Point {
        Point { x: x, y: y }
    }
    //display values of the structure's field
    fn display(&self){
        println!("x ={} y={}",self.x,self.y );
    }
}
fn main(){
    // Invoke the static method
    let p1 = Point::getInstance(10,20);
    p1.display();
}
// Output
// x =10 y=20