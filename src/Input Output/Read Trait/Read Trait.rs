// Read Trait
// Readers are components that your program can read bytes from. Examples include reading input from the keyboard, files, etc. The read_line() method of this trait can be used to read data, one line at a time, from a file or standard input stream.
//
// Sr.No	Trait	Method & Description
// 1	Read
// read_line(&mut line)->Result
//
// Reads a line of text and appends it to line, which is a String. The return value is an io::Result, the number of bytes read.