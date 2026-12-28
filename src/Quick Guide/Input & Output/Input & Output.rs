// Input/Output
// This chapter discusses how to accept values from the standard input (keyboard) and display values to the standard output (console). In this chapter, we will also discuss passing command line arguments.
//
// Reader and Writer Types
// Rusts standard library features for input and output are organized around two traits −
//
// Read
// Write
// Sr.No	Trait & Description	Example
// 1
// Read
//
// Types that implement Read have methods for byte-oriented input. Theyre called readers
//
// Stdin,File
// 2
// Write
//
// Types that implement Write support both byte-oriented and UTF-8 text output. Theyre called writers.
//
// Stdout,File
// Read Trait
// Readers are components that your program can read bytes from. Examples include reading input from the keyboard, files, etc. The read_line() method of this trait can be used to read data, one line at a time, from a file or standard input stream.
//
// Sr.No	Trait	Method & Description
// 1	Read
// read_line(&mut line)->Result
//
// Reads a line of text and appends it to line, which is a String. The return value is an io::Result, the number of bytes read.