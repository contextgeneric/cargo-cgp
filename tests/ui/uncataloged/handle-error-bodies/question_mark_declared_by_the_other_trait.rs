//! `?` on foreign errors whose source a bound by the other raise trait declares.
//!
//! A magic method calls `CanRaiseErrorWithContext` in a function with a receiver, and
//! `CanRaiseError` in one without. The bounds here are by the trait that the function does not
//! call, so they declare nothing for it, and each help makes the source known in another way.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E080

use core::num::ParseIntError;

use cgp::prelude::*;

pub struct Misread<'a>(pub &'a str);

pub fn read(raw: &str) -> Result<u16, Misread<'_>> {
    Err(Misread(raw))
}

#[cgp_fn]
#[handle_error]
#[uses(CanRaiseError<ParseIntError>)]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    Ok(raw.parse::<u16>()?)
}

#[cgp_fn]
#[handle_error]
#[uses(for<'a> CanRaiseError<Misread<'a>>)]
pub fn read_port(&self, raw: &str) -> Result<u16, Error> {
    Ok(read(raw)?)
}

#[cgp_fn]
#[handle_error]
#[uses(CanRaiseErrorWithContext<ParseIntError>)]
pub fn parse_plain(raw: &str) -> Result<u16, Error> {
    Ok(raw.parse::<u16>()?)
}

fn main() {}
