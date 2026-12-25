//! The three mistakes of a `#[handle_error]` body in functions without a receiver.
//!
//! The magic methods of such a function call `CanRaiseError` and `CanWrapError`, where those of a
//! method call the traits with a context. The tool words each mistake as in a method, and reads the
//! declared source of `question` from its `CanRaiseError` bound.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E080 CGP-E081 CGP-E082

use core::num::ParseIntError;

use cgp::prelude::*;

#[cgp_fn]
#[handle_error(ParseIntError)]
pub fn question(raw: &str) -> Result<u16, Error> {
    Ok(raw.parse::<u16>()?)
}

#[cgp_fn]
#[handle_error]
pub fn raise(raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().raise_error()
}

#[cgp_fn]
#[handle_error]
pub fn wrap(raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().wrap_error("port")
}

fn main() {}
