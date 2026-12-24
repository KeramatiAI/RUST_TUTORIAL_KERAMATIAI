// Modules
// A logical group of code is called a Module. Multiple modules are compiled into a unit called crate. Rust programs may contain a binary crate or a library crate. A binary crate is an executable project that has a main() method. A library crate is a group of components that can be reused in other projects. Unlike a binary crate, a library crate does not have an entry point (main() method). The Cargo tool is used to manage crates in Rust. For example, the network module contains networking related functions and the graphics module contains drawing-related functions. Modules are similar to namespaces in other programming languages. Third-party crates can be downloaded using cargo from crates.io.
//
// Sr.No	Term & Description
// 1
// crate
//
// Is a compilation unit in Rust; Crate is compiled to binary or library.
//
// 2
// cargo
//
// The official Rust package management tool for crates.
//
// 3
// module
//
// Logically groups code within a crate.
//
// 4
// crates.io
//
// The official Rust package registry.
//
// Syntax
//public module
pub mod a_public_module {
    pub fn a_public_function() {
        //public function
    }
    fn a_private_function() {
        //private function
    }
}
//private module
mod a_private_module {
    fn a_private_function() {
    }
}
// Modules can be public or private. Components in a private module cannot be accessed by other modules. Modules in Rust are private by default. On the contrary, functions in a public module can be accessed by other modules. Modules should be prefixed with pub keyword to make it public. Functions within a public module must also be made public.