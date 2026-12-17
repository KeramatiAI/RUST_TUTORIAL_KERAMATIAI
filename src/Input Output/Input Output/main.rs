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
