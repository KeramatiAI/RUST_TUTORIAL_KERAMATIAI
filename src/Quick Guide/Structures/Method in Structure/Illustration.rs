// Illustration
// The following example defines a structure Rectangle with fields − width and height. A method area is defined within the structure's context. The area method accesses the structure's fields via the self keyword and calculates the area of a rectangle.

//define dimensions of a rectangle
struct Rectangle {
    width:u32, height:u32
}

//logic to calculate area of a rectangle
impl Rectangle {
    fn area(&self)->u32 {
        //use the . operator to fetch the value of a field via the self keyword
        self.width * self.height
    }
}

fn main() {
    // instanatiate the structure
    let small = Rectangle {
        width:10,
        height:20
    };
    //print the rectangle's area
    println!("width is {} height is {} area of Rectangle is {}",small.width,small.height,small.area());
}
// Output
// width is 10 height is 20 area of Rectangle is 200
// Static Method in Structure
// Static methods can be used as utility methods. These methods exist even before the structure is instantiated. Static methods are invoked using the structure's name and can be accessed without an instance. Unlike normal methods, a static method will not take the &self parameter.