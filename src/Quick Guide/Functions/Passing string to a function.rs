// Passing string to a function
// The main() function passes a string object to the display() function.

fn main(){
    let name:String = String::from("TutorialsPoint");
    display(name);
    //cannot access name after display
}
fn display(param_name:String){
    println!("param_name value is :{}",param_name);
}

// Output
// param_name value is :TutorialsPoint