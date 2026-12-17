/*
CommandLine Arguments
CommandLine arguments are passed to a program before executing it. They are like parameters passed to functions. CommandLine parameters can be used to pass values to the main() function. The std::env::args() returns the commandline arguments.

Illustration
The following example passes values as commandLine arguments to the main() function. The program is created in a file name main.rs.
*/
//main.rs
fn main(){
   let cmd_line = std::env::args();
   println!("No of elements in arguments is :{}",cmd_line.len());
   //print total number of values passed
   for arg in cmd_line {
      println!("[{}]",arg); //print all values passed
      as commandline arguments
   }
}
/*The program will generate a file main.exe once compiled. Multiple command line parameters should be separated by space. Execute main.exe from the terminal as main.exe hello tutorialspoint.

NOTE − hello and tutorialspoint are commandline arguments.

Output
No of elements in arguments is :3
[main.exe]
[hello]
[tutorialspoint]
The output shows 3 arguments as the main.exe is the first argument.
 */

/*
Illustration
The following program calculates the sum of values passed as commandline arguments. A list integer values separated by space is passed to program.
*/
fn main(){
   let cmd_line = std::env::args();
   println!("No of elements in arguments is
   :{}",cmd_line.len());
   // total number of elements passed

   let mut sum = 0;
   let mut has_read_first_arg = false;

   //iterate through all the arguments and calculate their sum

   for arg in cmd_line {
      if has_read_first_arg { //skip the first argument since it is the exe file name
         sum += arg.parse::<i32>().unwrap();
      }
      has_read_first_arg = true;
      // set the flag to true to calculate sum for the subsequent arguments.
   }
   println!("sum is {}",sum);
}
/*
On executing the program as main.exe 1 2 3 4, the output will be −

No of elements in arguments is :5
sum is 10
 */