// Smart Pointers
// Rust allocates everything on the stack by default. You can store things on the heap by wrapping them in smart pointers like Box. Types like Vec and String implicitly help heap allocation. Smart pointers implement traits listed in the table below. These traits of the smart pointers differentiate them from an ordinary struct −
//
// Sr.No	Trait name	Package & Description
// 1	Deref
// std::ops::Deref
//
// Used for immutable dereferencing operations, like *v.
//
// 2	Drop
// std::ops::Drop
//
// Used to run some code when a value goes out of scope. This is sometimes called a destructor
//
// In this chapter, we will learn about the Box smart pointer. We will also learn how to create a custom smart pointer like Box.