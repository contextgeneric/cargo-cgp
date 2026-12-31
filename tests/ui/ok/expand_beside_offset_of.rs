//! A constant from `offset_of!`, beside CGP code that has nothing to do with it.
//!
//! `offset_of!` expands to `k#offset_of(…)`, which the parser of `cargo cgp expand` does not know.
//! Only the value of the constant may stay as the compiler prints it, and the fields of `App` read
//! in CGP's own notation.

use cgp::prelude::*;

#[derive(HasField)]
pub struct App {
    pub name: String,
}

pub const NAME_OFFSET: usize = core::mem::offset_of!(App, name);

fn main() {}
