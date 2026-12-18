// tep 2 - Include references to external libraries
// This example needs to generate a random number. Since the internal standard library does not provide random number generation logic, we need to look at external libraries or crates. Let us use rand crate which is available at crates.io website crates.io
//
// The rand is a rust library for random number generation. Rand provides utilities to generate random numbers, to convert them to useful types and distributions, and some randomness-related algorithms.
//
// The following diagram shows crate.io website and search result for rand crate.
//
// external libraries
// Copy the version of rand crate to the Cargo.toml file rand = "0.5.5".
//
// [package]
// name = "guess-game-app"
// version = "0.1.0"
// authors = ["Mohtashim"]
//
// [dependencies]
// rand = "0.5.5"