//! A foreign function that is declared `safe`, beside CGP code that has nothing to do with it.
//!
//! The parser of `cargo cgp expand` keeps `safe fn` as bare tokens, which its printer does not
//! know. Only the block of the declaration may stay as the compiler prints it, and the fields of
//! `App` read in CGP's own notation.

use cgp::prelude::*;

#[derive(HasField)]
pub struct App {
    pub name: String,
}

unsafe extern "C" {
    pub safe fn abs(value: i32) -> i32;
}

fn main() {}
