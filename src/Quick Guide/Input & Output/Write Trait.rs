// Write Trait
// Writers are components that your program can write bytes to. Examples include printing values to the console, writing to files, etc. The write() method of this trait can be used to write data to a file or standard output stream.
//
// Sr.No	Trait	Method & Description
// 1	Write
// write(&buf)->Result
//
// Writes some of the bytes in the slice buf to the underlying stream. It returns an io::Result, the number of bytes written.